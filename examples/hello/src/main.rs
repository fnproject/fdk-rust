use fdk::{fdk_fn, Result, RuntimeContext};

#[fdk_fn]
fn hello(_: &mut RuntimeContext, name: String) -> Result<String> {
    let name = name.trim();
    let name = if name.is_empty() { "world" } else { name };

    Ok(format!("Hello, {name}!"))
}
