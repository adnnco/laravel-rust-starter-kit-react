pub mod email_verification;
pub mod password_confirmation;
pub mod password_reset_links;
pub mod password_resets;
pub mod registration;
pub mod sessions;
pub mod two_factor_challenge;

/// The default `password` rule, in the format password managers read from the `passwordrules` attribute.
pub const PASSWORD_RULES: &str = "minlength: 8;";
