pub mod password;
pub mod profile;
pub mod recovery_codes;
pub mod security;
pub mod two_factor;
pub mod two_factor_confirmation;

use laravel::inertia;
use serde_json::json;

fn success_toast(message: &str) -> laravel::Result<()> {
    inertia::flash("toast", json!({ "type": "success", "message": message }))
}
