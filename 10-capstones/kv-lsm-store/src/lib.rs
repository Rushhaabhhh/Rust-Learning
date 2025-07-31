//! Capstone 2: Persistent Log-Structured Key-Value Store (Bitcask-style WAL + Index + Compaction).
//!
//! Architecture:
//! - Every `set(k, v)` or `remove(k)` appends a framed record to an append-only WAL file ($O(1)$ sequential I/O).
//! - An in-memory `HashMap<String, u64>` maps every live key to its exact byte offset in the log.
//! - On startup (`open`), the store replays the WAL sequentially to rebuild the index (crash recovery!).
//! - `compact()` rewrites ONLY live keys into a fresh log file and atomically renames it over the old log.

use std::collections::HashMap;
use std::fs::{self, File, OpenOptions};
use std::io::{self, BufReader, BufWriter, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};

const OP_SET: u8 = 1;
const OP_DEL: u8 = 2;

pub struct KvStore {
    log_path: PathBuf,
    writer: BufWriter<File>,
    reader: BufReader<File>,
    index: HashMap<String, u64>,
    uncompacted_records: usize,
}

impl KvStore {
    /// Opens or creates a persistent log-structured KV store at `log_path`, replaying
    /// existing WAL records to restore the in-memory index.
    pub fn open(log_path: impl AsRef<Path>) -> io::Result<Self> {
        let log_path = log_path.as_ref().to_path_buf();
        if let Some(parent) = log_path.parent() {
            fs::create_dir_all(parent)?;
        }

        let mut file_for_write = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&log_path)?;
        let file_for_read = File::open(&log_path)?;

        let mut reader = BufReader::new(file_for_read);
        let (index, uncompacted_records, valid_end) = replay_wal(&mut reader)?;
        if file_for_write.metadata()?.len() != valid_end {
            file_for_write.set_len(valid_end)?;
            file_for_write.sync_data()?;
        }
        file_for_write.seek(SeekFrom::End(0))?;

        Ok(Self {
            log_path,
            writer: BufWriter::new(file_for_write),
            reader,
            index,
            uncompacted_records,
        })
    }

    /// Appends a `SET` record to the WAL and updates the in-memory byte-offset index.
    pub fn set(&mut self, key: impl Into<String>, value: impl Into<String>) -> io::Result<()> {
        let key = key.into();
        let value = value.into();
        let offset = self.writer.stream_position()?;
        write_record(&mut self.writer, OP_SET, key.as_bytes(), value.as_bytes())?;
        self.writer.flush()?;
        self.writer.get_ref().sync_data()?;

        if self.index.insert(key, offset).is_some() {
            self.uncompacted_records += 1;
        }
        Ok(())
    }

    /// Reads a value in $O(1)$ by seeking directly to the indexed byte offset in the WAL.
    pub fn get(&mut self, key: &str) -> io::Result<Option<String>> {
        let Some(&offset) = self.index.get(key) else {
            return Ok(None);
        };
        self.reader.seek(SeekFrom::Start(offset))?;
        let Some((op, _k, v)) = read_record(&mut self.reader)? else {
            return Ok(None);
        };
        if op == OP_SET {
            let val =
                String::from_utf8(v).map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
            Ok(Some(val))
        } else {
            Ok(None)
        }
    }

    /// Appends a tombstone `DEL` record and removes the key from the in-memory index.
    pub fn remove(&mut self, key: &str) -> io::Result<bool> {
        if !self.index.contains_key(key) {
            return Ok(false);
        }
        write_record(&mut self.writer, OP_DEL, key.as_bytes(), &[])?;
        self.writer.flush()?;
        self.writer.get_ref().sync_data()?;
        self.index.remove(key);
        self.uncompacted_records += 2; // superseded SET + tombstone DEL
        Ok(true)
    }

    pub fn len(&self) -> usize {
        self.index.len()
    }

    pub fn is_empty(&self) -> bool {
        self.index.is_empty()
    }

    pub fn uncompacted_records(&self) -> usize {
        self.uncompacted_records
    }

    /// Rewrites only currently live keys to a temporary compacted log and atomically
    /// replaces the active WAL file, reclaiming stale/deleted disk space.
    pub fn compact(&mut self) -> io::Result<()> {
        let tmp_path = self.log_path.with_extension("compact.tmp");
        let tmp_file = OpenOptions::new()
            .create(true)
            .truncate(true)
            .write(true)
            .open(&tmp_path)?;
        let mut tmp_writer = BufWriter::new(tmp_file);
        let mut new_index = HashMap::with_capacity(self.index.len());

        let entries: Vec<(String, u64)> = self
            .index
            .iter()
            .map(|(k, &off)| (k.clone(), off))
            .collect();

        for (key, old_offset) in entries {
            self.reader.seek(SeekFrom::Start(old_offset))?;
            if let Some((OP_SET, k_bytes, v_bytes)) = read_record(&mut self.reader)? {
                let new_offset = tmp_writer.stream_position()?;
                write_record(&mut tmp_writer, OP_SET, &k_bytes, &v_bytes)?;
                new_index.insert(key, new_offset);
            }
        }
        tmp_writer.flush()?;
        tmp_writer.get_ref().sync_data()?;
        drop(tmp_writer);

        let mut writer = OpenOptions::new().append(true).open(&tmp_path)?;
        writer.seek(SeekFrom::End(0))?;
        let reader = File::open(&tmp_path)?;
        fs::rename(&tmp_path, &self.log_path)?;
        self.writer = BufWriter::new(writer);
        self.reader = BufReader::new(reader);
        self.index = new_index;
        self.uncompacted_records = 0;
        Ok(())
    }
}

fn write_record<W: Write>(w: &mut W, op: u8, key: &[u8], val: &[u8]) -> io::Result<()> {
    let key_len = u32::try_from(key.len())
        .map_err(|_| io::Error::new(io::ErrorKind::InvalidInput, "key too large"))?;
    let val_len = u32::try_from(val.len())
        .map_err(|_| io::Error::new(io::ErrorKind::InvalidInput, "value too large"))?;
    w.write_all(&[op])?;
    w.write_all(&key_len.to_be_bytes())?;
    w.write_all(&val_len.to_be_bytes())?;
    w.write_all(key)?;
    w.write_all(val)?;
    Ok(())
}

type Record = (u8, Vec<u8>, Vec<u8>);

fn read_record<R: Read>(r: &mut R) -> io::Result<Option<Record>> {
    let mut header = [0u8; 9];
    if r.read(&mut header[..1])? == 0 {
        return Ok(None);
    }
    r.read_exact(&mut header[1..])?;
    let op = header[0];
    let klen = u32::from_be_bytes([header[1], header[2], header[3], header[4]]) as usize;
    let vlen = u32::from_be_bytes([header[5], header[6], header[7], header[8]]) as usize;

    fn read_body(reader: &mut impl Read, len: usize) -> io::Result<Vec<u8>> {
        let mut data = Vec::new();
        reader.take(len as u64).read_to_end(&mut data)?;
        if data.len() != len {
            return Err(io::ErrorKind::UnexpectedEof.into());
        }
        Ok(data)
    }
    let key = read_body(r, klen)?;
    let val = read_body(r, vlen)?;
    Ok(Some((op, key, val)))
}

type Replay = (HashMap<String, u64>, usize, u64);

fn replay_wal(reader: &mut BufReader<File>) -> io::Result<Replay> {
    reader.seek(SeekFrom::Start(0))?;
    let mut index = HashMap::new();
    let mut uncompacted = 0usize;

    loop {
        let offset = reader.stream_position()?;
        let (op, k_bytes, _v) = match read_record(reader) {
            Ok(Some(record)) => record,
            Ok(None) => return Ok((index, uncompacted, offset)),
            Err(error) if error.kind() == io::ErrorKind::UnexpectedEof => {
                return Ok((index, uncompacted, offset));
            }
            Err(error) => return Err(error),
        };
        let key = String::from_utf8(k_bytes)
            .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
        match op {
            OP_SET => {
                if index.insert(key, offset).is_some() {
                    uncompacted += 1;
                }
            }
            OP_DEL => {
                if index.remove(&key).is_some() {
                    uncompacted += 2;
                }
            }
            _ => {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    format!("unknown WAL opcode {op}"),
                ));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn unique_temp_wal(name: &str) -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        std::env::temp_dir().join(format!("rust_learning_{name}_{nanos}.wal"))
    }

    #[test]
    fn reopens_a_torn_tail_and_indexes_subsequent_appends() {
        let path = unique_temp_wal("torn");
        KvStore::open(&path).unwrap().set("first", "one").unwrap();
        OpenOptions::new()
            .append(true)
            .open(&path)
            .unwrap()
            .write_all(&[OP_SET, 0, 0, 0, 2, 0, 0, 0, 1, b'a'])
            .unwrap();
        let mut db = KvStore::open(&path).unwrap();
        assert_eq!(db.len(), 1);
        db.set("second", "two").unwrap();
        assert_eq!(db.get("second").unwrap().as_deref(), Some("two"));
        db.compact().unwrap();
        db.set("third", "three").unwrap();
        assert_eq!(db.get("third").unwrap().as_deref(), Some("three"));
        drop(db);
        let mut db = KvStore::open(&path).unwrap();
        assert_eq!(db.len(), 3);
        assert_eq!(db.get("first").unwrap().as_deref(), Some("one"));
        drop(db);
        fs::remove_file(path).unwrap();
    }

    #[test]
    fn persists_across_reopen_and_compacts_stale_entries() {
        let wal_path = unique_temp_wal("kv_test");
        {
            let mut db = KvStore::open(&wal_path).unwrap();
            db.set("user:1", "alice").unwrap();
            db.set("user:2", "bob").unwrap();
            for i in 0..50 {
                db.set("user:1", format!("alice-v{i}")).unwrap();
            }
            assert!(db.remove("user:2").unwrap());
            assert!(!db.remove("missing").unwrap());
            assert_eq!(db.get("user:1").unwrap().as_deref(), Some("alice-v49"));
            assert_eq!(db.get("user:2").unwrap(), None);
        }

        let size_before = fs::metadata(&wal_path).unwrap().len();

        // Simulate crash recovery / restart from disk
        {
            let mut db = KvStore::open(&wal_path).unwrap();
            assert_eq!(db.len(), 1);
            assert_eq!(db.get("user:1").unwrap().as_deref(), Some("alice-v49"));
            assert!(db.uncompacted_records() >= 50);

            db.compact().unwrap();
            assert_eq!(db.uncompacted_records(), 0);
            assert_eq!(db.get("user:1").unwrap().as_deref(), Some("alice-v49"));
        }

        let size_after = fs::metadata(&wal_path).unwrap().len();
        assert!(size_after < size_before);
        let _ = fs::remove_file(&wal_path);
    }
}
