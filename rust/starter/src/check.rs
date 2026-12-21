use alloc::{string::String, vec::Vec};
pub fn message() -> Result<String, &'static str> {
    let mut values = Vec::new();
    values.try_reserve_exact(1).map_err(|_| "VEC FAIL")?;
    values.push(19u32);
    values.try_reserve_exact(1).map_err(|_| "GROW FAIL")?;
    values.push(23);
    if values.iter().sum::<u32>() != 42 {
        return Err("SUM FAIL");
    }
    let mut text = String::new();
    text.try_reserve_exact(32).map_err(|_| "STRING FAIL")?;
    text.push_str("Rust - ");
    text.push_str("APP HEAP OK");
    Ok(text)
}
