//! Static dispatch (monomorphization via generics / `impl Trait`) vs
//! Dynamic dispatch (trait objects `&dyn Trait` / `Box<dyn Trait>` via vtables).

/// Dyn-compatible (object-safe) trait:
/// - No `Self: Sized` requirement on the trait itself
/// - No generic methods (which cannot fit in a fixed vtable)
/// - No methods returning bare `Self`
pub trait Notifier {
    fn channel_name(&self) -> &'static str;
    fn format_alert(&self, msg: &str) -> String;
}

pub struct EmailNotifier {
    pub recipient: String,
}

impl Notifier for EmailNotifier {
    fn channel_name(&self) -> &'static str {
        "email"
    }

    fn format_alert(&self, msg: &str) -> String {
        format!("EMAIL({}) -> {msg}", self.recipient)
    }
}

pub struct SlackNotifier {
    pub channel: String,
}

impl Notifier for SlackNotifier {
    fn channel_name(&self) -> &'static str {
        "slack"
    }

    fn format_alert(&self, msg: &str) -> String {
        format!("SLACK(#{}) -> {msg}", self.channel)
    }
}

/// **Static Dispatch**: compiler generates a specialized machine-code copy for each
/// concrete `N` (`EmailNotifier`, `SlackNotifier`). Zero vtable lookup; fully inlineable!
pub fn send_static<N: Notifier>(notifier: &N, msg: &str) -> String {
    notifier.format_alert(msg)
}

/// **Dynamic Dispatch (borrowed)**: `&dyn Notifier` carries a data pointer and vtable metadata.
/// Allows heterogeneous collections (`Vec<Box<dyn Notifier>>`) at the cost of one indirect call.
pub fn send_dynamic(notifier: &dyn Notifier, msg: &str) -> String {
    notifier.format_alert(msg)
}

/// Heterogeneous broadcast across mixed notifier implementations stored as `Box<dyn Notifier>`.
pub fn broadcast_all(notifiers: &[Box<dyn Notifier>], msg: &str) -> Vec<String> {
    notifiers.iter().map(|n| n.format_alert(msg)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn static_and_dynamic_dispatch_produce_identical_behavior() {
        let email = EmailNotifier {
            recipient: "ops@example.com".into(),
        };
        let slack = SlackNotifier {
            channel: "alerts".into(),
        };

        assert_eq!(
            send_static(&email, "CPU 95%"),
            send_dynamic(&email, "CPU 95%")
        );
        assert_eq!(
            send_static(&slack, "CPU 95%"),
            send_dynamic(&slack, "CPU 95%")
        );
    }

    #[test]
    fn trait_objects_enable_heterogeneous_collections() {
        let channels: Vec<Box<dyn Notifier>> = vec![
            Box::new(EmailNotifier {
                recipient: "dev@example.com".into(),
            }),
            Box::new(SlackNotifier {
                channel: "deployments".into(),
            }),
        ];

        let delivered = broadcast_all(&channels, "v2.0 live");
        assert_eq!(
            delivered,
            vec![
                "EMAIL(dev@example.com) -> v2.0 live",
                "SLACK(#deployments) -> v2.0 live",
            ]
        );
    }
}
