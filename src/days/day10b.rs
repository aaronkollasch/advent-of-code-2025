use itertools::Itertools;
use rayon::iter::{IntoParallelIterator, ParallelIterator};

use crate::common::{BitVec, parse, parse_u8};

type Count = u16;
type Button = BitVec<Count>;
type State = Vec<Count>;

const MAX_NUM_BUTTONS: u32 = 13;
type CombTable = [Count; 2usize.pow(MAX_NUM_BUTTONS) + 1];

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
fn create_comb_table(buttons: &Vec<Button>) -> CombTable {
    let mut result = [0; _];
    let num_buttons = buttons.len();
    for comb_depth in 1..=num_buttons {
        for comb in buttons.iter().enumerate().combinations(comb_depth) {
            let mut comb_result = 0;
            let mut presses = Button::new(num_buttons);
            comb.iter().for_each(|&(i, b)| {
                comb_result ^= b.vec;
                presses.set_bit(i as Count);
            });
            result[presses.vec as usize] = comb_result;
        }
    }
    result
}

#[inline]
fn recursive_unit(target: &State, buttons: &Vec<Button>, comb_table: &CombTable) -> usize {
    if target.iter().sum::<Count>() == 0 {
        return 0;
    }
    let num_buttons = buttons.len();
    let target_bin = target
        .iter()
        .rev()
        .fold(0, |acc, num| (acc << 1) | (num % 2));
    comb_table
        .iter()
        .take(2usize.pow(num_buttons as u32))
        .enumerate()
        .filter_map(|(i, c)| {
            if *c != target_bin {
                return None;
            }
            let presses = i as Count;
            let presses = Button::from_int(presses, num_buttons);
            let mut new_target = target.clone();
            for i_button in presses.iter_set() {
                for i_light in buttons[i_button as usize].iter_set() {
                    if new_target[i_light as usize] > 0 {
                        new_target[i_light as usize] -= 1;
                    } else {
                        return None;
                    }
                }
            }
            new_target.iter_mut().for_each(|c| *c /= 2);
            Some(
                presses.vec.count_ones() as usize
                    + 2 * recursive_unit(&new_target, buttons, comb_table),
            )
        })
        .min()
        .unwrap_or(1_000_000)
}

fn compute_optimum(target: State, buttons: Vec<Button>) -> usize {
    let comb_table = create_comb_table(&buttons);
    recursive_unit(&target, &buttons, &comb_table)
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
