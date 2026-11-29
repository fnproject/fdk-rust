use fdk::{fdk_fn, Result, RuntimeContext};

#[fdk_fn]
fn handler(_: &mut RuntimeContext, i: String) -> Result<String> {
    Ok(format!(
        "Hello {}!",
        if i.is_empty() {
            "world"
        } else {
            i.trim_end_matches("\n")
        }
    ))
}
