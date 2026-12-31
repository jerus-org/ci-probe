/// Set to `false` in a scenario branch to make the shared checks fail.
pub const HEALTHY: bool = false;

#[cfg(test)]
mod tests {
    #[test]
    fn healthy() {
        assert!(super::HEALTHY);
    }
}
