use std::collections::HashMap;

use crate::{ block::Block, chunk::{Chunk, ChunkData}, render::MeshData, world_generator::{self, WorldGenerator} };

pub struct ChunkManager {
    chunks: HashMap<(i32, i32, i32), Chunk>,
    dirty_chunks: Vec<(i32, i32, i32)>,
    world_generator: WorldGenerator
}

impl ChunkManager {
    pub fn new(world_generator: WorldGenerator) -> Self {
        Self { chunks: [].into(), dirty_chunks: [].into(), world_generator }
    }

    pub fn loaded_chunk_count(&self) -> usize {
        self.chunks.len()
    }

    pub fn meshed_chunk_count(&self) -> usize {
        self.chunks
            .values()
            .filter(|chunk| chunk.is_meshed())
            .count()
    }

    pub fn get_chunk(&mut self, pos: (i32, i32, i32)) -> Option<&mut Chunk> {
      
        self.chunks.get_mut(&pos)
    }

    //pub fn queue_load_chunk() {}

    pub fn build_chunk_mesh(&mut self, pos: (i32, i32, i32)) -> Option<MeshData> {

      let neighbours = self.collect_neighbours(pos);
      let chunk = self.chunks.get_mut(&pos)?;
      let mesh = chunk.get_mesh(&neighbours);
      Some(MeshData::from_quad_groups(mesh, pos))
        /*let chunk = self.chunks.get_mut(&pos)?;

        let mesh = chunk.get_mesh(self); // mutably borrows both chunk + manager
        Some(MeshData::from_quad_groups(mesh, pos))*/
    }

    fn collect_neighbours(&self, pos: (i32, i32, i32)) -> NeighbourChunks {
        NeighbourChunks {
            pos_x: self.chunks.get(&(pos.0 + 1, pos.1, pos.2)).map(|c| c.clone_data()),
            neg_x: self.chunks.get(&(pos.0 - 1, pos.1, pos.2)).map(|c| c.clone_data()),
            pos_y: self.chunks.get(&(pos.0, pos.1 + 1, pos.2)).map(|c| c.clone_data()),
            neg_y: self.chunks.get(&(pos.0, pos.1 - 1, pos.2)).map(|c| c.clone_data()),
            pos_z: self.chunks.get(&(pos.0, pos.1, pos.2 + 1)).map(|c| c.clone_data()),
            neg_z: self.chunks.get(&(pos.0, pos.1, pos.2 - 1)).map(|c| c.clone_data()),
        }
    }

    fn ensure_neighbours_data_loaded(&mut self, pos: (i32, i32, i32)) {
        let (cx, cy, cz) = pos;
        let directions = [
            (1, 0, 0),
            (-1, 0, 0),
            (0, 1, 0),
            (0, -1, 0),
            (0, 0, 1),
            (0, 0, -1),
        ];

        for (dx, dy, dz) in directions {
            let neighbour_pos = (cx + dx, cy + dy, cz + dz);
            if !self.chunks.contains_key(&neighbour_pos) {
                // Load/generate neighbour data (voxel data only, not necessarily a mesh yet)
                self.load_chunk_data(neighbour_pos);
            }
        }
    }

    fn load_chunk_data(&mut self, pos: (i32, i32, i32)) {
        if self.chunks.contains_key(&pos) {
            return;
        }

        let mut new_chunk = Chunk::new(pos);
        self.world_generator.generate_chunk(pos, &mut new_chunk);

        //new_chunk.generate_data();

        self.chunks.insert(pos, new_chunk);
    }

    pub fn load_chunk(&mut self, pos: (i32, i32, i32)) {
        self.load_chunk_data(pos);
        self.ensure_neighbours_data_loaded(pos);
        self.dirty_chunks.push(pos);
    }

    pub fn take_dirty_chunks(&mut self) -> Vec<(i32, i32, i32)> {
        std::mem::take(&mut self.dirty_chunks)
    }
}


pub struct NeighbourChunks {
    pub pos_x: Option<ChunkData>,
    pub neg_x: Option<ChunkData>,
    pub pos_y: Option<ChunkData>,
    pub neg_y: Option<ChunkData>,
    pub pos_z: Option<ChunkData>,
    pub neg_z: Option<ChunkData>,
}
