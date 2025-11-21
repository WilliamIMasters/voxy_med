use std::time::Instant;

use criterion::{ BatchSize, Criterion, black_box, criterion_group, criterion_main };

use glam::IVec3;
use noise::Perlin;
use voxy_med::{
    chunk::Chunk,
    world_generator::{
        CompositeGenerator,
        TerrainGenerator,
        TopGrassGenerator,
        WaterGenerator,
        WorldGenProperties,
        WorldGenStep,
        WorldGenerator,
    },
};

#[derive(Default, Debug)]
struct WorldGenStats {
    terrain_times: Vec<u128>,
    water_times: Vec<u128>,
    grass_times: Vec<u128>,
    chunk_total_times: Vec<u128>,
    seed_total_times: Vec<u128>
}

impl WorldGenStats {
    fn print_summary(&self) {
        let avg = |v: &Vec<u128>| -> f64 {
            if v.is_empty() {
                return 0.0;
            }
            (v.iter().sum::<u128>() as f64) / (v.len() as f64)
        };

        println!("\n==== World Gen Benchmark Summary ====");
        println!("Average Terrain Step: {:.3} ms", avg(&self.terrain_times) / 1_000_000.0);
        println!("Average Water Step:   {:.3} ms", avg(&self.water_times) / 1_000_000.0);
        println!("Average Grass Step:   {:.3} ms", avg(&self.grass_times) / 1_000_000.0);
        println!("-------------------------------------");
        println!("Average Chunk Total:  {:.3} ms", avg(&self.chunk_total_times) / 1_000_000.0);
        println!("-------------------------------------");
        println!("World size:           16*16*16.  ");
        println!("Average Seed Total:   {:.3} ms", avg(&self.seed_total_times) / 1_000_000.0);
        println!("=====================================\n");
    }
}

fn get_test_chunk_positions(width: i32) -> Vec<IVec3> {
    let initial_gen_size = width;
    let half_gen_size = initial_gen_size / 2;

    let mut positions = Vec::new();

    for x in -half_gen_size..half_gen_size {
        for y in -half_gen_size..half_gen_size {
            for z in -half_gen_size..half_gen_size {
                positions.push(IVec3::new(x, y, z));
            }
        }
    }

    positions
}

fn benchmark_world_gen(c: &mut Criterion) {
    let seeds = [123, 456, 789];

    let chunk_positions = get_test_chunk_positions(16);

    /*let chunk_positions = [
        (0, 0, 0),
        (1, 0, 0),
        (0, 1, 0),
        (1, 1, 0),
    ];*/

    let mut stats = WorldGenStats::default();

    c.bench_function("world_generation_steps", |b| {
        // Criterion controls repetitions; you measure inside
        b.iter(|| {
            for seed in seeds {
                let seed_timer = Instant::now();
                let mut props = WorldGenProperties::new(seed);

                for &chunk_pos in &chunk_positions {
                    //let chunk_pos = IVec3::new(cx, cy, cz);

                    let mut chunk = Chunk::new((chunk_pos.x, chunk_pos.y, chunk_pos.z));

                    let start_total = Instant::now();

                    // --- Terrain ---
                    let t1 = Instant::now();
                    //TerrainGenerator.generate(&mut chunk, &props);
                    TerrainGenerator::new().apply(&mut chunk, chunk_pos, &mut props);
                    let terrain_time = t1.elapsed().as_nanos();
                    stats.terrain_times.push(terrain_time);

                    // --- Water ---
                    let t2 = Instant::now();
                    WaterGenerator::new().apply(&mut chunk, chunk_pos, &mut props);
                    let water_time = t2.elapsed().as_nanos();
                    stats.water_times.push(water_time);

                    // --- Grass ---
                    let t3 = Instant::now();
                    TopGrassGenerator::new().apply(&mut chunk, chunk_pos, &mut props);
                    let grass_time = t3.elapsed().as_nanos();
                    stats.grass_times.push(grass_time);

                    // Total
                    let total_time = start_total.elapsed().as_nanos();
                    stats.chunk_total_times.push(total_time);
                }
            
                let seed_time = seed_timer.elapsed().as_nanos();
                stats.seed_total_times.push(seed_time);
            }
        });
    });

    // Print summary after benchmark completes
    stats.print_summary();
}

criterion_group!(benches, benchmark_world_gen);
criterion_main!(benches);

//<S: WorldGenStep + 'static>
/*fn bench_step(c: &mut Criterion, step_name: String, step: &Box<dyn WorldGenStep>,) {
    let mut group = c.benchmark_group(format!("worldgen_step_{step_name}"));

    let seeds = [123, 987, 456, 42];
    let chunk_positions = [
        glam::IVec3::new(0, 0, 0),
        glam::IVec3::new(1, 0, 1),
        glam::IVec3::new(-1, 0, -1),
        glam::IVec3::new(4, 0, -2),
    ];

    for seed in seeds {
        group.bench_with_input(format!("seed_{seed}").as_str(), &seed, |b, &seed| {
            b.iter_batched(
                || {
                    // Setup phase before each iteration
                    let properties = WorldGenProperties { seed, sea_level: 0, terrain_noise: Perlin::new(seed) };

                    let chunk_pos = chunk_positions[(seed as usize) % chunk_positions.len()];

                    let mut chunk = Chunk::new((chunk_pos.x, chunk_pos.y, chunk_pos.z));

                    (properties, chunk, chunk_pos)
                },
                |(props, mut chunk, chunk_pos)| {
                    step.apply(&mut chunk, chunk_pos, &props);
                },
                BatchSize::SmallInput // Good for small chunks
            );
        });
    }

    group.finish();
}

fn worldgen_benchmark(c: &mut Criterion) {
    let seed = 0;
    /*let generator = CompositeGenerator::new(WorldGenProperties {
        seed: seed,
        sea_level: 0,
        terrain_noise: Perlin::new(seed),
    })
        .add(TerrainGenerator::new())
        .add(WaterGenerator::new())
        .add(TopGrassGenerator::new());*/
    let mut steps: Vec<Box<dyn WorldGenStep>> = Vec::new();
    steps.push(Box::new(TerrainGenerator::new()));
    steps.push(Box::new(WaterGenerator::new()));
    steps.push(Box::new(TopGrassGenerator::new()));

    for (i, step) in steps.iter().enumerate() {
        let step_name =  step.get_name();
        bench_step(
            c,
            format!("step_{step_name}"),
            step // implement clone_box on your step trait
        );
    }
}

criterion_group!(benches, worldgen_benchmark);
criterion_main!(benches);*/
