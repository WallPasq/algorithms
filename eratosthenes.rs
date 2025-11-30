fn prime_list(limit: usize) -> Option<Vec<usize>> {
    if limit < 2 {
        return None;
    }

    let mut primes_bool: Vec<bool> = vec![true; limit + 1];
    let calc_limit: usize = (limit as f64).sqrt().ceil() as usize;
    primes_bool[0] = false;
    primes_bool[1] = false;

    for number in 2..=calc_limit {
        if primes_bool[number] {
            for multiple in ((number * number)..=limit).step_by(number) {
                primes_bool[multiple] = false;
            }
        }
    }

    let primes: Vec<usize> = primes_bool
        .into_iter()
        .enumerate()
        .filter(|&(_index, is_prime)| is_prime)
        .map(|(index, _is_prime)| index)
        .collect();

    Some(primes)
}

fn main() {
    let primes: Vec<usize> = match prime_list(997) {
        Some(x) => x,
        _ => Vec::new(),
    };
    println!("{:?}", primes);
}
