use std::collections::{HashMap, hash_map::Entry};

use aoc_2026::{n_highest_by_key, n_lowest_by_key, parse};
use colored::Colorize;

fn main() {
    let container_ids = parse::line_seperated_numbers_input("01");
    print!("{} containers", container_ids.len().to_string().blue());

    let mut id_counts = HashMap::<u64, u64>::new();
    for &id in &container_ids {
        match id_counts.entry(id) {
            Entry::Occupied(occupied_entry) => {
                *occupied_entry.into_mut() += 1;
            }
            Entry::Vacant(vacant_entry) => {
                vacant_entry.insert(1);
            }
        }
    }
    println!(", {} unique ids", id_counts.len().to_string().blue());

    let most_common_3 = n_highest_by_key(3, id_counts.iter().map(copy_id_count), get_count);

    let id_product = most_common_3.into_iter().map(get_id).product::<u64>();
    println!(
        "product of 3 most common ids:  {}",
        id_product.to_string().green()
    );

    // --- Part Two ---
    let least_common_3 = n_lowest_by_key(3, id_counts, get_count);

    let id_product = least_common_3.into_iter().map(get_id).product::<u64>();
    println!(
        "product of 3 least common ids: {}",
        id_product.to_string().green()
    );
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
