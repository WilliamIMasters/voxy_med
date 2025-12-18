use std::sync::Arc;

use glam::IVec3;

use crate::{ chunk::Chunk, chunk_manager::NeighbourChunks, render::MeshData };

use crossbeam_channel::{ unbounded, Sender, Receiver };

pub struct MeshJob {
    pub chunk_pos: IVec3,
    pub chunk: Arc<Chunk>,
    pub neighbours: NeighbourChunks,
}

pub struct MeshResult {
    pub chunk_pos: IVec3,
    pub mesh: MeshData,
}

fn mesh_worker(job_rx: Receiver<MeshJob>, result_tx: Sender<MeshResult>) {
    while let Ok(job) = job_rx.recv() {
        //let mesh = MeshData {};

        //let _ = result_tx.send(MeshResult { chunk_pos: job.chunk_pos, mesh });
    }
}
