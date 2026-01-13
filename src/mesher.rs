use std::{ collections::HashMap, sync::Arc };

use glam::{ IVec2, IVec3 };

use crate::{
    chunk::{ self, Chunk, ChunkData },
    chunk_manager::{ self, ChunkColumn, ColumnData, NeighbourChunks, NeighbourColumns },
    render::MeshData,
};

use crossbeam_channel::{ Receiver, Sender, unbounded };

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
            chunk_with_neighbours
        );

        let _ = result_tx.send(MeshResult { chunk_pos: job.chunk_pos, mesh });
    }
}

pub struct ColumnMeshJob {
    pub column_pos: IVec2,
    pub column_data: ColumnData,
    pub neighbours: NeighbourColumns,
}

pub struct ColumnMeshResult {
    pub column_pos: IVec2,
    pub meshs: HashMap<i32, MeshData>,
}

pub fn column_mesh_worker(job_rx: Receiver<ColumnMeshJob>, result_tx: Sender<ColumnMeshResult>) {
    while let Ok(job) = job_rx.recv() {
        let mut meshes: HashMap<i32, MeshData> = [].into();

        for (y, chunk) in &job.column_data.chunks {
            let tst = job.neighbours.pos_x
                .as_ref()
                .and_then(|col| col.chunks.get(&y))
                .cloned();

            let chunk_neighbours = NeighbourChunks {
                pos_x: job.neighbours.pos_x
                    .as_ref()
                    .and_then(|col| col.chunks.get(&y))
                    .cloned(),
                neg_x: job.neighbours.neg_x
                    .as_ref()
                    .and_then(|col| col.chunks.get(&y))
                    .cloned(),

                pos_y: job.column_data.chunks.get(&(y + 1)).cloned(),
                neg_y: job.column_data.chunks.get(&(y - 1)).cloned(),

                pos_z: job.neighbours.pos_z
                    .as_ref()
                    .and_then(|col| col.chunks.get(&y))
                    .cloned(),
                neg_z: job.neighbours.neg_z
                    .as_ref()
                    .and_then(|col| col.chunks.get(&y))
                    .cloned(),
            };

            let quad_groups = chunk.generate_quadgroup(&chunk_neighbours);

            let chunk_with_neighbours = chunk_manager::ChunkWithNeighbours {
                center: chunk.clone(),
                neighbours: chunk_neighbours,
            };

            let mesh = MeshData::from_quad_groups(
                &quad_groups,
                (job.column_pos.x, *y, job.column_pos.y),
                chunk_with_neighbours
            );

            meshes.insert(*y, mesh);
        }

        let _ = result_tx.send(ColumnMeshResult {
            column_pos: job.column_pos,
            meshs: meshes,
        });

        /*let quad_groups = job.chunk.generate_quadgroup(&job.neighbours);

        let chunk_with_neighbours = chunk_manager::ChunkWithNeighbours {
            center: job.chunk,
            neighbours: job.neighbours,
        };

        let mesh = MeshData::from_quad_groups(
            &quad_groups,
            (job.chunk_pos.x, job.chunk_pos.y, job.chunk_pos.z),
            chunk_with_neighbours
        );

        let _ = result_tx.send(MeshResult { chunk_pos: job.chunk_pos, mesh });*/
    }
}
