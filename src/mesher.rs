use std::sync::Arc;

use glam::IVec3;

use crate::{
    chunk::{self, Chunk, ChunkData},
    chunk_manager::{self, NeighbourChunks},
    render::MeshData,
};

use crossbeam_channel::{Receiver, Sender, unbounded};

pub struct MeshJob {
    pub chunk_pos: IVec3,
    pub chunk: Arc<ChunkData>,
    pub neighbours: NeighbourChunks,
}

pub struct MeshResult {
    pub chunk_pos: IVec3,
    pub mesh: MeshData,
}

pub fn mesh_worker(job_rx: Receiver<MeshJob>, result_tx: Sender<MeshResult>) {
    while let Ok(job) = job_rx.recv() {
        let quad_groups = job.chunk.generate_quadgroup(&job.neighbours);

        let chunk_with_neighbours = chunk_manager::ChunkWithNeighbours {
            center: job.chunk,
            neighbours: job.neighbours,
        };

        let mesh = MeshData::from_quad_groups(
            &quad_groups,
            (job.chunk_pos.x, job.chunk_pos.y, job.chunk_pos.z),
            chunk_with_neighbours,
        );

        let _ = result_tx.send(MeshResult { chunk_pos: job.chunk_pos, mesh });
    }
}
