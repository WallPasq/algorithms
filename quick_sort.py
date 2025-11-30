from typing import Any, Protocol


class Ord(Protocol):
    def __lt__(self, other: Any, /) -> bool: ...
    def __le__(self, other: Any, /) -> bool: ...
    def __gt__(self, other: Any, /) -> bool: ...
    def __ge__(self, other: Any, /) -> bool: ...


def partition[T: Ord](array: list[T], left: int, right: int) -> int:
    i: int = left + 1
    j: int = right
    index_pivot: int = left + (right - left) // 2
    array[left], array[index_pivot] = array[index_pivot], array[left]

    while i <= j:
        while i <= j and array[i] <= array[left]:
            i += 1

        while i <= j and array[j] > array[left]:
            j -= 1

        if i < j:
            array[i], array[j] = array[j], array[i]

    array[left], array[j] = array[j], array[left]
    return j


def quick_sort[T: Ord](array: list[T]):
    if len(array) <= 1:
        return

    left: int = 0
    right: int = len(array) - 1
    stack: list[tuple[int, int]] = [(left, right)]

    while stack:
        left, right = stack.pop()
        j = partition(array, left, right)

        if j > 0 and left < (j - 1):
            stack.append((left, j - 1))

        if right > (j + 1):
            stack.append((j + 1, right))


if __name__ == "__main__":
    array: list[int] = [5, 3, 0, 10, 7, 8, 5, 2]
    quick_sort(array)
    print(array)
