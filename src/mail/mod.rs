use laravel::mail::Mailable;

/// Tells the owner of an account, at the address it used before, that its email address changed.
#[derive(Mailable)]
#[mail(subject = "Your email address was changed")]
pub struct EmailChanged {
    pub name: String,
}
