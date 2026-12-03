#![forbid(unsafe_code)]
//! Pure policy preview. No operating-system execution, identity, or grants.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Action {
    Diagnose,
    RestartService,
    InstallPackage,
    RestartWorkload,
    ChangeNetwork,
    Recovery,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Review {
    Denied,
    RoutineReview,
    OwnerReview,
    RecoveryReview,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Preview {
    pub review: Review,
    pub reason: &'static str,
}
impl Action {
    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "diagnose" => Some(Self::Diagnose),
            "restart-service" => Some(Self::RestartService),
            "install-package" => Some(Self::InstallPackage),
            "restart-workload" => Some(Self::RestartWorkload),
            "change-network" => Some(Self::ChangeNetwork),
            "recovery" => Some(Self::Recovery),
            _ => None,
        }
    }
}
// Fixed synthetic inventory. No caller-supplied roles, policy files or arbitrary commands.
const INVENTORY: &[(Action, &str, &str)] = &[
    (Action::Diagnose, "demo-host", "demo-health"),
    (Action::RestartService, "demo-host", "demo.service"),
    (Action::InstallPackage, "demo-host", "demo-package"),
    (Action::RestartWorkload, "demo-host", "demo-workload"),
    (Action::ChangeNetwork, "demo-host", "demo-network"),
    (Action::Recovery, "demo-host", "demo-recovery"),
];
fn deny(reason: &'static str) -> Preview {
    Preview {
        review: Review::Denied,
        reason,
    }
}
pub fn preview(action: &str, host: &str, target: &str, lockdown: bool) -> Preview {
    if lockdown {
        return deny("simulation lockdown");
    }
    let Some(action) = Action::parse(action) else {
        return deny("unknown action");
    };
    if !INVENTORY.contains(&(action, host, target)) {
        return deny("not an exact synthetic inventory match");
    }
    let (review, reason) = match action {
        Action::Diagnose => (Review::RoutineReview, "diagnostic scope review"),
        Action::RestartService | Action::RestartWorkload => {
            (Review::OwnerReview, "service availability impact")
        }
        Action::InstallPackage => (
            Review::OwnerReview,
            "package provenance and dependency review",
        ),
        Action::ChangeNetwork => (Review::OwnerReview, "network impact and rollback review"),
        Action::Recovery => (Review::RecoveryReview, "owner-operated recovery only"),
    };
    Preview { review, reason }
}
impl Review {
    pub fn label(self) -> &'static str {
        match self {
            Self::Denied => "denied",
            Self::RoutineReview => "routine-review",
            Self::OwnerReview => "owner-review",
            Self::RecoveryReview => "recovery-review",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn diagnostic() {
        assert_eq!(
            preview("diagnose", "demo-host", "demo-health", false).review,
            Review::RoutineReview
        );
    }
    #[test]
    fn service() {
        assert_eq!(
            preview("restart-service", "demo-host", "demo.service", false).review,
            Review::OwnerReview
        );
    }
    #[test]
    fn package() {
        assert_eq!(
            preview("install-package", "demo-host", "demo-package", false).review,
            Review::OwnerReview
        );
    }
    #[test]
    fn workload() {
        assert_eq!(
            preview("restart-workload", "demo-host", "demo-workload", false).review,
            Review::OwnerReview
        );
    }
    #[test]
    fn network() {
        assert_eq!(
            preview("change-network", "demo-host", "demo-network", false).review,
            Review::OwnerReview
        );
    }
    #[test]
    fn recovery() {
        assert_eq!(
            preview("recovery", "demo-host", "demo-recovery", false).review,
            Review::RecoveryReview
        );
    }
    #[test]
    fn lockdown_overrides_all() {
        for &(a, h, t) in INVENTORY {
            let label = match a {
                Action::Diagnose => "diagnose",
                Action::RestartService => "restart-service",
                Action::InstallPackage => "install-package",
                Action::RestartWorkload => "restart-workload",
                Action::ChangeNetwork => "change-network",
                Action::Recovery => "recovery",
            };
            assert_eq!(preview(label, h, t, true).review, Review::Denied);
        }
    }
    #[test]
    fn unknown_action() {
        assert_eq!(
            preview("execute", "demo-host", "demo-health", false).review,
            Review::Denied
        );
    }
    #[test]
    fn unregistered_host() {
        assert_eq!(
            preview("diagnose", "other-host", "demo-health", false).review,
            Review::Denied
        );
    }
    #[test]
    fn cross_action_target() {
        assert_eq!(
            preview("diagnose", "demo-host", "demo.service", false).review,
            Review::Denied
        );
    }
    #[test]
    fn malformed_targets() {
        for t in [
            "",
            "*",
            "../demo-health",
            "demo-health ",
            "demo-health\n",
            "--help",
            "demo-health; true",
            "DEMO-HEALTH",
            "demo-health\0",
            "ｄemo-health",
        ] {
            assert_eq!(
                preview("diagnose", "demo-host", t, false).review,
                Review::Denied
            );
        }
    }
}

pub mod lifecycle;
