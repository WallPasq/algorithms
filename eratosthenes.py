def prime_list(limit: int) -> list[int] | None:
    if limit < 2:
        return None

    primes_bool: list[bool] = [True] * (limit + 1)
    calc_limit: int = int(limit**0.5)
    primes_bool[0] = False
    primes_bool[1] = False

    for number in range(2, calc_limit + 1):
        if primes_bool[number]:
            for multiple in range(number * number, limit + 1, number):
                primes_bool[multiple] = False

    primes: list[int] = [
        index for index, is_prime in enumerate(primes_bool) if is_prime
    ]

    return primes


if __name__ == "__main__":
    print(prime_list(997))
