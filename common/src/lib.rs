/// Raw puzzle input, shared by the CLI and every day's solution.
pub struct Input(String);

impl Input {
  pub fn new(raw: String) -> Self { Self(raw) }

  /// The untouched input text.
  pub fn raw(&self) -> &str { &self.0 }

  /// Each line of the input with surrounding whitespace removed.
  pub fn lines(&self) -> impl Iterator<Item = &str> {
    self.0.lines().map(str::trim)
  }
}
