use laravel::console::{Console, command};

use crate::support::read_only;

/// Turn the deploy-window read-only mode "on" or "off", or show its "status"; reads are served and writes get a 503
#[command("readonly")]
async fn toggle(console: &mut Console, state: String) -> laravel::Result<u8> {
    match state.as_str() {
        "on" => read_only::enable()?,
        "off" => read_only::disable()?,
        "status" => {}
        _ => {
            console.error("State must be \"on\", \"off\" or \"status\"");

            return Ok(2);
        }
    }

    console.info(format!(
        "Read-only mode is {}",
        if read_only::is_active() { "ON" } else { "OFF" }
    ));

    Ok(0)
}
