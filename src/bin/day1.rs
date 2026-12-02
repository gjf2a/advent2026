use advent2026::{Part, advent_main, all_lines};
use hash_histogram::HashHistogram;

fn main() -> anyhow::Result<()> {
    advent_main(|filename, part, _| {
        let mut histogram: HashHistogram<u64, usize> = HashHistogram::new();
        for line in all_lines(filename)? {
            let line = line.parse::<u64>()?;
            histogram.bump(&line);
        }
        let ranked = histogram.ranking();
        let answer = match part {
            Part::One => ranked[0] * ranked[1] * ranked[2],
            Part::Two => {
                let len = ranked.len();
                ranked[len - 3] * ranked[len - 2] * ranked[len - 1]
            }
        };
        println!("{answer}");
        Ok(())
    })
}
