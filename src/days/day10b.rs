use std::{collections::HashMap, hash::BuildHasherDefault};

use hashbrown::HashMap as HashBrownHashMap;
use itertools::Itertools;
use nohash::NoHashHasher;
use rayon::iter::{IntoParallelIterator, ParallelIterator};

use crate::common::{BitVec, parse, parse_u8};

type Count = u16;
type Button = BitVec<Count>;
type State = Vec<Count>;

type CombHashMap = HashMap<Count, State, BuildHasherDefault<NoHashHasher<Count>>>;
type ResultCache = HashBrownHashMap<State, usize>;

/*
 * for machine i, we can collect the set of buttons that together must be pressed at least n times
 * prioritize buttons that hit a lot of machines
 *
 * machine 0: buttons (0, 1) and (0, 2)
 * machine 1: buttons (1, 3) and (0, 1)
 * machine 2: buttons (2), (2, 3), and (0, 2)
 * machine 3: buttons (3), (1, 3), and (2, 3)
 *
 * minimize button press sum p_i
 * subject to sum p_i * b_i = j
 *
 * sub-problem:
 * given current state j_i, how can we add some minimum combination of p_i such that j_i + sum p_i * b_i = j_final?
 *
 * working from the final node j_final, let the quality heuristic be sum(j)
 * push states to the heap, adding 1 to each p_i and updating j, excluding any that are out of bounds (any j < 0)
 */

#[inline]
fn create_comb_map(buttons: &[Button]) -> CombHashMap {
    let num_buttons = buttons.len();
    let mut result: CombHashMap = HashMap::with_capacity_and_hasher(
        2usize.pow(num_buttons as u32),
        BuildHasherDefault::default(),
    );
    let mut c = State::with_capacity(4);
    c.push(0);
    result.insert(0, c);
    for comb_depth in 1..=num_buttons {
        for comb in buttons.iter().enumerate().combinations(comb_depth) {
            let mut comb_result = 0;
            let mut presses = Button::new(num_buttons);
            comb.iter().for_each(|&(i, b)| {
                comb_result ^= b.vec;
                presses.set_bit(i as Count);
            });
            if let Some(c) = result.get_mut(&comb_result) {
                c.push(presses.vec);
            } else {
                let mut c = State::with_capacity(4);
                c.push(presses.vec);
                result.insert(comb_result, c);
            }
        }
    }
    result
}

#[inline]
fn recursive_unit(
    target: &State,
    buttons: &Vec<Button>,
    comb_map: &CombHashMap,
    result_cache: &mut ResultCache,
) -> usize {
    if target.iter().sum::<Count>() == 0 {
        return 0;
    }
    let num_buttons = buttons.len();
    let target_bin = target
        .iter()
        .rev()
        .fold(0, |acc, num| (acc << 1) | (num % 2));
    #[cfg(debug_assertions)]
    println!("{}", target_bin);
    if let Some(matching_presses) = comb_map.get(&target_bin) {
        matching_presses
            .iter()
            .map(|&presses| {
                let presses = Button::from_int(presses, num_buttons);
                let mut new_target = target.clone();
                for i_button in presses.iter_set() {
                    for i_light in buttons[i_button as usize].iter_set() {
                        if new_target[i_light as usize] > 0 {
                            new_target[i_light as usize] -= 1;
                        } else {
                            return 1_000_000;
                        }
                    }
                }
                new_target.iter_mut().for_each(|c| *c /= 2);
                let recursive_result = match result_cache.get(&new_target) {
                    Some(r) => {
                        #[cfg(debug_assertions)]
                        println!("cache hit! {:?}", new_target);
                        *r
                    }
                    None => {
                        let r = recursive_unit(&new_target, buttons, comb_map, result_cache);
                        result_cache.insert(new_target.clone(), r);
                        r
                    }
                };
                #[cfg(debug_assertions)]
                println!(
                    "{} {:?} -> {:?} -> {}",
                    presses, target, new_target, recursive_result
                );
                presses.vec.count_ones() as usize + 2 * recursive_result
            })
            .min()
            .unwrap_or(1_000_000)
    } else {
        1_000_000
    }
}

fn compute_optimum(target: State, buttons: Vec<Button>) -> usize {
    let comb_map = create_comb_map(&buttons);
    let mut result_cache = ResultCache::with_capacity(64);
    #[cfg(debug_assertions)]
    println!("{:?}", comb_map);
    let result = recursive_unit(&target, &buttons, &comb_map, &mut result_cache);
    #[cfg(debug_assertions)]
    println!("RESULT: {}", result);
    result
}

pub fn get_result(input: &[u8]) -> usize {
    let problems = input
        .split(|&b| b == b'\n')
        .filter(|&l| !l.is_empty())
        .map(|l| {
            let mut iter = l.split(|&c| c == b' ');
            let indicators = iter.next().unwrap();
            let n_buttons = indicators.len() - 2;
            let mut buttons = iter.collect::<Vec<_>>();
            let target: Vec<Count> = {
                let j = buttons.pop().unwrap();
                j[1..j.len() - 1].split(|&c| c == b',').map(parse).collect()
            };
            let buttons: Vec<Button> = {
                buttons
                    .iter()
                    .map(|&b| {
                        let button: Count = b[1..b.len() - 1]
                            .split(|&c| c == b',')
                            .fold(0, |acc, num| acc | (1 << parse_u8(num)));
                        BitVec::from_int(button, n_buttons)
                    })
                    .collect()
            };
            (target, buttons)
        })
        .collect_vec();

    problems
        .into_par_iter()
        .map(|(target, buttons)| compute_optimum(target, buttons))
        .sum()
}

pub fn main() {
    print!("{} ", get_result(include_bytes!("../../inputs/day10.txt")));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn correct_example_result() {
        let result = get_result(include_bytes!("../../inputs/day10.example.txt"));
        assert_eq!(result, 33);
    }

    #[test]
    fn correct_result() {
        let result = get_result(include_bytes!("../../inputs/day10.txt"));
        assert_eq!(result, 20617);
    }
}
