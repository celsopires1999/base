pub fn somar(a: i32, b: i32) -> i32 {
    a + b
}

#[cfg(test)]
#[path = "./__tests__/math.rs"]
mod tests;
