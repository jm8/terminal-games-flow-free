use rand::{seq::SliceRandom, thread_rng};

pub fn generate(n: usize) -> Vec<((usize, usize), (usize, usize))> {
    _ = n;
    let six = include_bytes!("./6_6x6");
    let thingi: Vec<[((u8, u8), (u8, u8)); 6]> = six
        .chunks_exact(24)
        .map(|record| {
            let mut chunks = record.chunks_exact(4);

            std::array::from_fn(|_| {
                let c = chunks.next().unwrap();
                ((c[0], c[1]), (c[2], c[3]))
            })
        })
        .collect();

    let (bx, mx, by, my) = [
        (0, 1, 0, 1),
        (5, 0xff, 0, 1),
        (5, 0xff, 5, 0xff),
        (0, 1, 5, 0xff),
    ]
    .choose(&mut thread_rng())
    .unwrap();

    let mut thingus = thingi.choose(&mut thread_rng()).unwrap().clone();

    thingus.shuffle(&mut thread_rng());

    thingus
        .iter()
        .map(|&((a, b), (c, d))| {
            (
                ((mx * a + bx) as usize, (my * b + by) as usize),
                ((mx * c + bx) as usize, (my * d + by) as usize),
            )
        })
        .collect()
}
