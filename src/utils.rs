// Copyright (c) 2016. See AUTHORS file.
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//    http://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.

use std::{cell::RefCell, cmp::min};

#[inline(always)]
pub fn min3(a: usize, b: usize, c: usize) -> usize {
   return min(min(a, b), c);
}

#[inline(always)]
pub fn min4(a: usize, b: usize, c: usize, d: usize) -> usize {
   return min(min(min(a, b), c), d); 
}

/// Minimize the heap allocation of `vec![vec![0; j]; i]`
pub fn with_usize_map<F, R>(i: usize, j: usize, f: F) -> R
where
    F: FnOnce(&mut Vec<Vec<usize>>) -> R,
{
    thread_local! {
        static MAP: RefCell<Vec<Vec<usize>>> = RefCell::new(vec![]);
    }

    MAP.with(|map| {
        let map = &mut *map.borrow_mut();
        for sub in &mut *map {
            if sub.len() < j {
                sub.resize(j, 0);
            }
            sub[..j].fill(0);
        }
        if map.len() < i {
            map.resize_with(i, || vec![0; j]);
        }
        f(map)
    })
}

#[cfg(test)]
mod tests {
    use super::with_usize_map;

    #[test]
    fn with_usize_map_test() {
        let (i, j, n) = with_usize_map(300, 200, |map| {
            (map.len(), map[0].len(), map[0][0])
        });
        assert!(i >= 300);
        assert!(j >= 200);
        assert_eq!(n, 0);
    }
}
