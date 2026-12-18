use std::collections::HashSet;

/// Returns the lowest port >= base not already in `used`. Base is 18765
/// per the design (section 3); each concurrently connected device gets
/// base, base+1, base+2, ... on the desktop (host) side.
pub fn allocate_port(base: u16, used: &HashSet<u16>) -> u16 {
    let mut candidate = base;
    while used.contains(&candidate) {
        candidate += 1;
    }
    candidate
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn returns_base_when_nothing_used() {
        assert_eq!(allocate_port(18765, &HashSet::new()), 18765);
    }

    #[test]
    fn skips_used_ports_in_order() {
        let used: HashSet<u16> = [18765, 18766].into_iter().collect();
        assert_eq!(allocate_port(18765, &used), 18767);
    }

    #[test]
    fn fills_gaps_rather_than_always_incrementing_from_base() {
        let used: HashSet<u16> = [18765].into_iter().collect();
        assert_eq!(allocate_port(18765, &used), 18766);
    }
}
