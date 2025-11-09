use noise::{ NoiseFn, Perlin };

use crate::{ block::Block, chunk::Chunk };

pub struct WorldGenerator {
    seed: u32,
    terrain_noise: Perlin,
}

impl WorldGenerator {
    pub fn new(seed: u32) -> Self {
        Self {
            seed,
            terrain_noise: Perlin::new(seed),
        }
    }

    pub fn generate_chunk(&self, chunk_pos: (i32, i32, i32), chunk: &mut Chunk) {
        let chunk_size = Chunk::CHUNK_WIDTH as f64;
        let world_x = (chunk_pos.0 as f64) * chunk_size;
        let world_y = (chunk_pos.1 as f64) * chunk_size;
        let world_z = (chunk_pos.2 as f64) * chunk_size;

        for x in 0..Chunk::CHUNK_WIDTH {
            for z in 0..Chunk::CHUNK_WIDTH {
                let wx = world_x + (x as f64);
                let wz = world_z + (z as f64);

                // Sample heightmap from noise
                let height = (self.terrain_noise.get([wx * 0.02, wz * 0.02]) * 10.0 + 20.0) as i32;

                for y in 0..Chunk::CHUNK_HEIGHT {
                    let wy = world_y + y as f64;

                    let i = Chunk::linearize(x, y, z);

                    /*if(x == 3 && z == 3) {
                        chunk.data.blocks[i] = Block::Empty;
                        continue;
                    }*/

                    // Fill based on world height
                    if (wy as i32) == height {
                        chunk.data.blocks[i] = Block::grass();
                    }else if (wy as i32) < height {
                        chunk.data.blocks[i] = Block::stone();
                    } else {
                        chunk.data.blocks[i] = Block::Empty;
                    }
                }
            }
        }
    }
}
