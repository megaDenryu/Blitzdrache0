//! 弱圧縮性SPHによる少量3D流体のCPU参照計算(M10判断59)。

#[path = "sph/density.rs"]
mod density;
#[path = "sph/error.rs"]
mod error;
#[path = "sph/kernel.rs"]
mod kernel;
#[path = "sph/particle.rs"]
mod particle;
#[path = "sph/spec.rs"]
mod spec;
#[path = "sph/step.rs"]
mod step;
#[cfg(test)]
#[path = "sph/刻みtests.rs"]
mod 刻みtests;

pub use density::calc粒子法流体の密度;
pub use error::粒子法流体の計算条件の生成Error;
pub use particle::流体粒子;
pub use spec::粒子法流体の計算条件;
pub use step::粒子法流体を一ステップ進める;
