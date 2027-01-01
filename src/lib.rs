/// Set to `false` in a scenario branch to make the shared checks fail.
pub const HEALTHY: bool = true;

#[cfg(test)]
mod tests {
    #[test]
    #[allow(clippy::assertions_on_constants)]
    fn healthy() {
        assert!(super::HEALTHY);
    }
}
