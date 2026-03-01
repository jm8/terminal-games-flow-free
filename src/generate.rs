use std::thread;

use rand::seq::IndexedRandom;

#[derive(Clone, Copy, Debug)]
struct Cell {
    north: bool,
    east: bool,
    south: bool,
    west: bool,
}

pub fn generate(n: usize) {
    let valids = vec![
        Cell {
            north: false,
            east: true,
            south: false,
            west: true,
        },
        Cell {
            north: true,
            east: false,
            south: true,
            west: false,
        },
        Cell {
            north: true,
            east: true,
            south: false,
            west: false,
        },
        Cell {
            north: false,
            east: true,
            south: true,
            west: false,
        },
        Cell {
            north: false,
            east: false,
            south: true,
            west: true,
        },
        Cell {
            north: true,
            east: false,
            south: false,
            west: true,
        },
        Cell {
            north: false,
            east: true,
            south: false,
            west: false,
        },
        Cell {
            north: false,
            east: false,
            south: true,
            west: false,
        },
        Cell {
            north: true,
            east: false,
            south: false,
            west: false,
        },
        Cell {
            north: false,
            east: false,
            south: false,
            west: true,
        },
    ];

    let initial_wave_function = |x, y| {
        valids
            .iter()
            .filter(|c| {
                if x == 0 && c.west {
                    return false;
                }
                if x == n - 1 && c.east {
                    return false;
                }
                if y == 0 && c.north {
                    return false;
                }
                if y == n - 1 && c.south {
                    return false;
                }
                true
            })
            .copied()
            .collect::<Vec<_>>()
    };
    let mut wave_function = (0..n)
        .flat_map(move |y| (0..n).map(move |x| initial_wave_function(x, y)))
        .collect::<Vec<_>>();

    let min = wave_function
        .iter()
        .map(|x| x.len())
        .filter(|x| *x > 1)
        .min()
        .unwrap();
    let at_min = wave_function
        .iter()
        .enumerate()
        .filter_map(|(i, x)| (x.len() == min).then_some(i))
        .collect::<Vec<_>>();
    let mut rng = rand::rng();
    let i = *at_min.choose(&mut rng).unwrap();

    wave_function[i] = vec![*wave_function[i].choose(&mut rng).unwrap()];

    eprintln!("{:#?}", wave_function);
    todo!()
}

#[test]
fn test_x() {
    generate(6);
}
