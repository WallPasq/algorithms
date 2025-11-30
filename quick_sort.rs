fn partition<T: Ord>(array: &mut [T], left: usize, right: usize) -> usize {
    let mut i: usize = left + 1;
    let mut j: usize = right;
    let index_pivot: usize = left + (right - left) / 2;
    array.swap(left, index_pivot);

    while i <= j {
        while i <= j && array[i] <= array[left] {
            i += 1;
        }

        while i <= j && array[j] > array[left] {
            j -= 1;
        }

        if i < j {
            array.swap(i, j);
        }
    }

    array.swap(left, j);
    j
}

fn quick_sort<T: Ord>(array: &mut [T]) {
    if array.len() <= 1 {
        return;
    }

    let left: usize = 0;
    let right: usize = array.len() - 1;
    let mut stack: Vec<(usize, usize)> = vec![(left, right)];

    while let Some((left, right)) = stack.pop() {
        let j = partition(array, left, right);

        if j > 0 && left < (j - 1) {
            stack.push((left, j - 1));
        }

        if right > (j + 1) {
            stack.push((j + 1, right));
        }
    }
}

fn main() {
    let mut array: Vec<u8> = vec![5, 3, 0, 10, 7, 8, 5, 2];
    quick_sort(&mut array);
    println!("{:?}", array);
}
