fn trim_me(input: &str) -> &str {
    // TODO: Remove whitespace from both ends of a string.
    input.trim()
}

fn compose_me(input: &str) -> String {
    // TODO: Add " world!" to the string! There are multiple ways to do this.
    const SUFFIX: &str = " world!";
    let mut s = String::with_capacity(input.len() + SUFFIX.len());
    s.push_str(input);
    s.push_str(SUFFIX);
    s
}

fn replace_me(input: &str) -> String {
    // TODO: Replace "cars" in the string with "balloons".
    const BALLOONS: &str = "balloons";
    const CARS: &str = "cars";
    // let mut s = String::with_capacity(input.len() + BALLOONS.len() - CARS.len());
    // s.push_str(input);
    input.replace(CARS, BALLOONS)
}

fn main() {
    // You can optionally experiment here.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trim_a_string() {
        assert_eq!(trim_me("Hello!     "), "Hello!");
        assert_eq!(trim_me("  What's up!"), "What's up!");
        assert_eq!(trim_me("   Hola!  "), "Hola!");
        assert_eq!(trim_me("Hi!"), "Hi!");
    }

    #[test]
    fn compose_a_string() {
        assert_eq!(compose_me("Hello"), "Hello world!");
        assert_eq!(compose_me("Goodbye"), "Goodbye world!");
    }

    #[test]
    fn replace_a_string() {
        assert_eq!(
            replace_me("I think cars are cool"),
            "I think balloons are cool",
        );
        assert_eq!(
            replace_me("I love to look at cars"),
            "I love to look at balloons",
        );
    }
}
