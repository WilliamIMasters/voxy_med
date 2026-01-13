use std::{ collections::HashMap, iter::Map, sync::Arc };

use glam::{ IVec2, IVec3, Vec3 };

use crate::{ block::Block, chunk::{ Chunk, ChunkData }, render::MeshData, world_generator::WorldGenerator };

const CHUNK_BUILD_LIMIT: usize = 16;
pub struct ChunkManager {
    //chunks: HashMap<(i32, i32, i32), Chunk>,
    //dirty_chunks: Vec<(i32, i32, i32)>,

    chunk_columns: HashMap<(i32, i32), ChunkColumn>,
    dirty_chunk_columns: Vec<(i32, i32)>,

    world_generator: WorldGenerator,

    //chunks_to_unload: Vec<(i32, i32, i32)>,
    //chunk_statuses: HashMap<(i32, i32, i32), ChunkStatus>,
    column_statuses: HashMap<(i32, i32), ChunkStatus>,
}

impl ChunkManager {
    pub fn new(world_generator: WorldGenerator) -> Self {
        Self {
            //chunks: [].into(),
            //dirty_chunks: [].into(),

            chunk_columns: [].into(),
            column_statuses: [].into(),
            dirty_chunk_columns: [].into(),

            world_generator,

            //chunks_to_unload: [].into(),
            //chunk_statuses: [].into(),
        }
    }

    /*pub fn get_chunk_statuses(&self) -> &HashMap<(i32, i32, i32), ChunkStatus> {
        &self.chunk_statuses
    }*/

    pub fn loaded_chunk_count(&self) -> usize {
        self.chunk_columns.len() * 16
    }

    pub fn get_column(&self, pos: (i32, i32)) -> Option<&ChunkColumn> {
        self.chunk_columns.get(&pos)
    }

    pub fn get_chunk(&self, pos: (i32, i32, i32)) -> Option<&Chunk> {
        //self.chunks.get(&pos)
        self.get_column((pos.0, pos.2)).and_then(|cc| cc.chunks.get(&pos.1))
    }

    pub fn get_chunk_mut(&mut self, pos: (i32, i32, i32)) -> Option<&mut Chunk> {
        //self.chunks.get_mut(&pos)
        self.chunk_columns.get_mut(&(pos.0, pos.2)).and_then(|cc| cc.chunks.get_mut(&pos.1))
    }

    //pub fn queue_load_chunk() {}

    /*pub fn build_chunk_mesh(&mut self, pos: (i32, i32, i32)) -> Option<MeshData> {
        let neighbours = self.collect_neighbours(pos);
        let chunk = self.chunks.get(&pos)?;
        let mesh = chunk.data.generate_quadgroup(&neighbours);

        let chunk_with_neighbours = ChunkWithNeighbours {
            center: chunk.data.clone(),
            neighbours: neighbours,
        };
        Some(MeshData::from_quad_groups(
            &mesh,
            pos,
            chunk_with_neighbours,
        ))
        /*let chunk = self.chunks.get_mut(&pos)?;

        let mesh = chunk.get_mesh(self); // mutably borrows both chunk + manager
        Some(MeshData::from_quad_groups(mesh, pos))*/
    }*/

    pub fn collect_neighbour_columns(&self, pos: (i32, i32)) -> NeighbourColumns {
        NeighbourColumns {
            pos_x: ColumnData::from_column(self.get_column((pos.0 + 1, pos.1))),
            neg_x: ColumnData::from_column(self.get_column((pos.0 - 1, pos.1))),
            pos_z: ColumnData::from_column(self.get_column((pos.0, pos.1 + 1))),
            neg_z: ColumnData::from_column(self.get_column((pos.0, pos.1 - 1))),
        }
    }

    pub fn collect_neighbours(&self, pos: (i32, i32, i32)) -> NeighbourChunks {
        NeighbourChunks {
            pos_x: self.get_chunk((pos.0 + 1, pos.1, pos.2)).map(|c| c.data.clone()),
            neg_x: self.get_chunk((pos.0 - 1, pos.1, pos.2)).map(|c| c.data.clone()),
            pos_y: self.get_chunk((pos.0, pos.1 + 1, pos.2)).map(|c| c.data.clone()),
            neg_y: self.get_chunk((pos.0, pos.1 - 1, pos.2)).map(|c| c.data.clone()),
            pos_z: self.get_chunk((pos.0, pos.1, pos.2 + 1)).map(|c| c.data.clone()),
            neg_z: self.get_chunk((pos.0, pos.1, pos.2 - 1)).map(|c| c.data.clone()),
        }
    }

    fn ensure_neighbour_columns_data_loaded(&mut self, pos: (i32, i32)) {
        let (cx, cz) = pos;
        let directions = [
            (1, 0),
            (-1, 0),
            (0, 1),
            (0, -1),
        ];

        for (dx, dz) in directions {
            let neighbour_pos = (cx + dx, cz + dz);
            if !self.chunk_columns.contains_key(&neighbour_pos) {
                // Load/generate neighbour data (voxel data only, not necessarily a mesh yet)
                self.load_chunk_column_data(neighbour_pos);
            }
        }
    }
    /*fn ensure_neighbours_data_loaded(&mut self, pos: (i32, i32, i32)) {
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
    }*/

    fn load_chunk_column_data(&mut self, pos: (i32, i32)) {
        if self.chunk_columns.contains_key(&pos) {
            return;
        }

        let mut chunk_column = ChunkColumn::new();

        let min_y = -8;
        let max_y = 8;

        for y in min_y..=max_y {
            let chunk_pos = (pos.0, y, pos.1);
            let mut new_chunk = Chunk::new(chunk_pos);
            // self.world_generator.generate_chunk(pos, &mut new_chunk);
            new_chunk.data = Arc::new(self.world_generator.generate_chunk_data(chunk_pos));
            chunk_column.chunks.insert(y, new_chunk);
        }

        self.chunk_columns.insert(pos, chunk_column);
    }

    /*fn load_chunk_data(&mut self, pos: (i32, i32, i32)) {
        if self.chunks.contains_key(&pos) {
            return;
        }

        let mut new_chunk = Chunk::new(pos);
        // self.world_generator.generate_chunk(pos, &mut new_chunk);
        new_chunk.data = Arc::new(self.world_generator.generate_chunk_data(pos));
        self.chunks.insert(pos, new_chunk);
        //self.chunk_statuses.insert(pos, ChunkStatus::Loaded);

        //new_chunk.generate_data();
    }*/

    pub fn load_chunk_column(&mut self, pos: (i32, i32)) {
        self.load_chunk_column_data(pos);
        self.ensure_neighbour_columns_data_loaded(pos);
        self.dirty_chunk_columns.push(pos);
        self.column_statuses.insert(pos, ChunkStatus::Meshed);
    }

    /*pub fn load_chunk(&mut self, pos: (i32, i32, i32)) {
        self.load_chunk_data(pos);
        self.ensure_neighbours_data_loaded(pos);
        self.dirty_chunks.push(pos);
        //self.chunk_statuses.insert(pos, ChunkStatus::Meshed);
    }*/

    pub fn load_column_if_not_loaded(&mut self, pos: &IVec2) {
        let pos_tuple = (pos.x, pos.y);
        if !self.column_statuses.contains_key(&pos_tuple) {
            self.load_chunk_column(pos_tuple);
        } else if self.column_statuses[&pos_tuple] != ChunkStatus::Meshed {
            self.load_chunk_column(pos_tuple);
        }
        /*if !self.chunk_columns.contains_key(&pos_tuple) {
            self.load_chunk_column(pos_tuple);
        }*/
        /*if !self.chunk_statuses.contains_key(&pos_tuple) {
            self.load_chunk(pos_tuple);
        } else if self.chunk_statuses[&pos_tuple] != ChunkStatus::Meshed {
            self.load_chunk(pos_tuple);
        }*/
    }

    //pub fn take_dirty_chunks(&mut self, quantity: usize) -> Vec<(i32, i32, i32)> {
    pub fn take_dirty_columns(&mut self, quantity: usize) -> Vec<(i32, i32)> {
        //return std::mem::take(&mut self.dirty_chunks);

        if self.dirty_chunk_columns.is_empty() {
            return Vec::new();
        }

        if self.dirty_chunk_columns.len() <= quantity {
            return std::mem::take(&mut self.dirty_chunk_columns);
        }

        // Otherwise split the vector:
        let remaining_start = quantity;

        // Take the first N chunks (0..quantity)
        let taken = self.dirty_chunk_columns[..quantity].to_vec();

        // Leave the rest in `dirty_chunks`
        self.dirty_chunk_columns = self.dirty_chunk_columns.split_off(remaining_start);

        taken
    }
    /*pub fn take_chunks_to_unload(&mut self) -> Vec<(i32, i32, i32)> {
        std::mem::take(&mut self.chunks_to_unload)
    }*/

    pub fn get_block_global(&self, x: i32, y: i32, z: i32) -> Option<Block> {
        let local_block_pos = LocalBlockPos::from_global(x, y, z);

        // Get the chunk (if it exists)
        let chunk = match self.get_chunk((local_block_pos.chunk_x, local_block_pos.chunk_y, local_block_pos.chunk_z)) {
            Some(c) => c,
            None => {
                return None;
            } // Or whatever represents empty space
        };

        // Get the block within the chunk
        Some(chunk.get_lin(local_block_pos.block_i))
    }

    pub fn set_block_global(&mut self, x: i32, y: i32, z: i32, block: Block) {
        let local_block_pos = LocalBlockPos::from_global(x, y, z);

        let chunk = match
            self.get_chunk_mut((local_block_pos.chunk_x, local_block_pos.chunk_y, local_block_pos.chunk_z))
        {
            Some(c) => c,
            None => {
                return;
            } // Or whatever represents empty space
        };

        chunk.set_block(local_block_pos.block_i, block);
        self.block_updated(&local_block_pos);
    }

    fn block_updated(&mut self, block_pos: &LocalBlockPos) {
        self.dirty_chunk_columns.insert(0, (block_pos.chunk_x, block_pos.chunk_z));

        // block on x boarder
        if block_pos.local_x == 0 {
            self.dirty_chunk_columns.insert(0, (block_pos.chunk_x - 1, block_pos.chunk_z));
        } else if block_pos.local_x == (Chunk::CHUNK_WIDTH as i32) - 1 {
            self.dirty_chunk_columns.insert(0, (block_pos.chunk_x + 1, block_pos.chunk_z));
        }

        // block on x boarder
        if block_pos.local_z == 0 {
            self.dirty_chunk_columns.insert(0, (block_pos.chunk_x, block_pos.chunk_z - 1));
        } else if block_pos.local_z == (Chunk::CHUNK_WIDTH as i32) - 1 {
            self.dirty_chunk_columns.insert(0, (block_pos.chunk_x, block_pos.chunk_z + 1));
        }

        // TODO if x y z == 0 or 15 -> update neigboring chunk
    }

    /*pub fn unload_chunk(&mut self, pos: (i32, i32, i32)) {
        // self.chunks.remove(&pos);
        //self.chunk_statuses.insert(pos, ChunkStatus::Loaded);
        self.chunks_to_unload.push(pos);
    }*/

    pub fn required_chunk_columns_around_pos(pos: IVec2, radius: i32) -> Vec<IVec2> {
        let mut needed = Vec::new();

        for x in -radius..=radius {
            for z in -radius..=radius {
                let chunk_column_pos = IVec2::new(pos.x + x, pos.y + z);
                //self.chunk_manager.load_chunk_if_not_loaded(chunk_pos);
                needed.push(chunk_column_pos);
            }
        }
        needed
    }

    pub fn required_chunks_around_pos(pos: IVec3, radius: i32) -> Vec<IVec3> {
        let min_y = -8;
        let max_y = 8;

        let mut needed = Vec::new();

        for x in -radius..=radius {
            for y in min_y..=max_y {
                for z in -radius..=radius {
                    let chunk_pos = IVec3::new(pos.x + x, y, pos.z + z);
                    //self.chunk_manager.load_chunk_if_not_loaded(chunk_pos);
                    needed.push(chunk_pos);
                }
            }
        }
        needed
    }
}

pub struct ChunkColumn {
    chunks: HashMap<i32, Chunk>,
}

impl ChunkColumn {
    pub fn new() -> Self {
        ChunkColumn { chunks: [].into() }
    }
}

#[derive(PartialEq)]
pub enum ChunkStatus {
    Loaded,
    Meshed,
}

pub struct LocalBlockPos {
    pub chunk_x: i32,
    pub chunk_y: i32,
    pub chunk_z: i32,
    pub chunk_pos: IVec3,

    pub local_x: i32,
    pub local_y: i32,
    pub local_z: i32,
    pub local_pos: IVec3,

    pub block_i: usize,
}
impl LocalBlockPos {
    pub fn from_global_vec3(pos: Vec3) -> Self {
        Self::from_global(pos.x as i32, pos.y as i32, pos.z as i32)
    }
    pub fn from_global(x: i32, y: i32, z: i32) -> Self {
        const CHUNK_SIZE: i32 = 16;

        // Compute which chunk this block belongs to
        let chunk_x = x.div_euclid(CHUNK_SIZE);
        let chunk_y = y.div_euclid(CHUNK_SIZE);
        let chunk_z = z.div_euclid(CHUNK_SIZE);
        let chunk_pos = IVec3::new(chunk_x, chunk_y, chunk_z);

        // Compute the local block coordinates within that chunk
        let local_x = x.rem_euclid(CHUNK_SIZE);
        let local_y = y.rem_euclid(CHUNK_SIZE);
        let local_z = z.rem_euclid(CHUNK_SIZE);
        let local_pos = IVec3::new(local_x, local_y, local_z);

        return Self {
            chunk_x,
            chunk_y,
            chunk_z,
            chunk_pos,

            local_x,
            local_y,
            local_z,
            local_pos,

            block_i: Chunk::linearize(local_x as usize, local_y as usize, local_z as usize),
        };
    }
}

pub struct ChunkWithNeighbours {
    pub center: Arc<ChunkData>,
    pub neighbours: NeighbourChunks,
}
impl ChunkWithNeighbours {
    pub fn new(center: Arc<ChunkData>, neighbours: NeighbourChunks) -> Self {
        Self { center, neighbours }
    }

    pub fn get(&self, x: i32, y: i32, z: i32) -> Block {
        // ✅ If inside this chunk’s bounds
        /*if (0..Chunk::X as i32).contains(&x)
            && (0..Chunk::Y as i32).contains(&y)
            && (0..Chunk::Z as i32).contains(&z)
        {
            return self.center.get(x as usize, y as usize, z as usize);
        }*/
        if x > 0 && x < (Chunk::X as i32) && y > 0 && y < (Chunk::Y as i32) && z > 0 && z < (Chunk::Z as i32) {
            return self.center.get(x as usize, y as usize, z as usize);
        }
        return Block::Empty;
        // ✅ Determine which neighbour to use
        /*let (nx, ny, nz, chunk_opt): (usize, usize, usize, Option<ChunkData>) = if x < 0 {
            (
                (x + (Chunk::X as i32)) as usize,
                y as usize,
                z as usize,
                self.neighbours.neg_x,
            )
        } else if x >= (Chunk::X as i32) {
            (
                (x - (Chunk::X as i32)) as usize,
                y as usize,
                z as usize,
                self.neighbours.pos_x,
            )
        } else if y < 0 {
            (
                x as usize,
                (y + (Chunk::Y as i32)) as usize,
                z as usize,
                self.neighbours.neg_y,
            )
        } else if y >= (Chunk::Y as i32) {
            (
                x as usize,
                (y - (Chunk::Y as i32)) as usize,
                z as usize,
                self.neighbours.pos_y,
            )
        } else if z < 0 {
            (
                x as usize,
                y as usize,
                (z + (Chunk::Z as i32)) as usize,
                self.neighbours.neg_z,
            )
        } else if z >= (Chunk::Z as i32) {
            (
                x as usize,
                y as usize,
                (z - (Chunk::Z as i32)) as usize,
                self.neighbours.pos_z,
            )
        } else {
            return Block::Empty; // should never happen
        };

        // ✅ Try to get voxel from neighbour
        if let Some(neighbour) = chunk_opt {
            neighbour.get(nx, ny, nz)
        } else {
            Block::Empty
        }*/
    }
}

pub struct NeighbourChunks {
    pub pos_x: Option<Arc<ChunkData>>,
    pub neg_x: Option<Arc<ChunkData>>,
    pub pos_y: Option<Arc<ChunkData>>,
    pub neg_y: Option<Arc<ChunkData>>,
    pub pos_z: Option<Arc<ChunkData>>,
    pub neg_z: Option<Arc<ChunkData>>,
}
pub struct ColumnData {
    pub chunks: HashMap<i32, Arc<ChunkData>>,
}
impl ColumnData {
    pub fn from_column(chunk_column: Option<&ChunkColumn>) -> Option<Self> {
        match chunk_column {
            Some(column) =>
                Some(Self {
                    chunks: column.chunks
                        .iter()
                        .map(|(i, k)| (*i, k.data.clone()))
                        .collect(),
                    //.map(|(i, k)| (i, k.data.clone()))
                    //.collect(),
                }),
            None => None,
        }
    }
}
pub struct NeighbourColumns {
    pub pos_x: Option<ColumnData>,
    pub neg_x: Option<ColumnData>,
    pub pos_z: Option<ColumnData>,
    pub neg_z: Option<ColumnData>,
}
