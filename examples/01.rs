use std::collections::{HashMap, hash_map::Entry};

use aoc_2026::{n_highest_by_key, n_lowest_by_key, parse};
use colored::Colorize;

fn main() {
    let container_ids = parse::line_separated_numbers_input("01");
    print!("{} containers", container_ids.len().to_string().blue());

    let id_counts = count_ids(&container_ids);
    println!(", {} unique ids", id_counts.len().to_string().blue());

    let most_common_3 = n_highest_by_key(3, id_counts.iter().map(copy_id_count), get_count);

    let id_product = most_common_3.iter().copied().map(get_id).product::<u64>();
    println!(
        "\n3 most common ids: {}",
        most_common_3
            .into_iter()
            .map(get_id)
            .map(|n| n.to_string())
            .collect::<Vec<String>>()
            .join(", ")
            .blue()
    );
    println!("  product: {}", id_product.to_string().green());

    // --- Part Two ---
    let least_common_3 = n_lowest_by_key(3, id_counts, get_count);

    let id_product = least_common_3.iter().copied().map(get_id).product::<u64>();
    println!(
        "\n3 least common ids: {}",
        least_common_3
            .into_iter()
            .map(get_id)
            .map(|n| n.to_string())
            .collect::<Vec<String>>()
            .join(", ")
            .blue()
    );
    println!("  product: {}", id_product.to_string().green());
}

fn count_ids(container_ids: &[u64]) -> HashMap<u64, u64> {
    let mut counts = HashMap::<u64, u64>::new();

    for &id in container_ids {
        match counts.entry(id) {
            Entry::Occupied(occupied_entry) => {
                *occupied_entry.into_mut() += 1;
            }
            Entry::Vacant(vacant_entry) => {
                vacant_entry.insert(1);
            }
        }
    }

    counts
}

fn copy_id_count((id, count): (&u64, &u64)) -> (u64, u64) {
    (*id, *count)
}
fn get_id((id, _): (u64, u64)) -> u64 {
    id
}
fn get_count((_, count): &(u64, u64)) -> u64 {
    *count
}

#[cfg(test)]
mod test {
    use std::collections::HashMap;

    use aoc_2026::{n_highest_by_key, n_lowest_by_key};

    use crate::{copy_id_count, count_ids, get_count, get_id};

    const TEST_INPUT: [u64; 21] = [
        57, 57, 55, 57, 76, 78, 57, 45, 43, 78, 43, 76, 43, 78, 57, 45, 57, 76, 43, 43, 76,
    ];
    const TEST_MOST_COMMON_3: [u64; 3] = [57, 43, 76];
    const TEST_LEAST_COMMON_3: [u64; 3] = [55, 45, 78];

    fn test_id_counts() -> HashMap<u64, u64> {
        count_ids(&TEST_INPUT)
    }

    #[test]
    fn most_common_3() {
        let id_counts = test_id_counts();

        let most_common_3_counts =
            n_highest_by_key(3, id_counts.iter().map(copy_id_count), get_count);
        let most_common_3 = most_common_3_counts
            .into_iter()
            .map(get_id)
            .collect::<Vec<u64>>();
        assert_eq!(&most_common_3, &TEST_MOST_COMMON_3);
    }

    #[test]
    fn least_common_3() {
        let id_counts = test_id_counts();

        let least_common_3_counts =
            n_lowest_by_key(3, id_counts.iter().map(copy_id_count), get_count);
        let least_common_3 = least_common_3_counts
            .into_iter()
            .map(get_id)
            .collect::<Vec<u64>>();
        assert_eq!(&least_common_3, &TEST_LEAST_COMMON_3);
    }
}
