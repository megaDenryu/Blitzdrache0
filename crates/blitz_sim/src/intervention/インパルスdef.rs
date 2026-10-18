//! インパルスが、生成時に有限性を確かめた位置と力を保持する。

use blitz_math::{ワールド, 位置, 力};

use super::インパルスの生成errordef::インパルスの生成Error;

/// 位置と力を持つ介入の材料。GPUでの消費経路はまだ無い。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct インパルス {
    位置: 位置<ワールド>,
    力: 力<ワールド>,
}

impl blitz_design::M不変Data for インパルス {}

impl インパルス {
    /// 位置と力の非有限の成分を拒む。
    pub fn try_new(位置: 位置<ワールド>, 力: 力<ワールド>) -> Result<Self, インパルスの生成Error> {
        if ![位置.x().値(), 位置.y().値(), 位置.z().値()].into_iter().all(f32::is_finite) {
            return Err(インパルスの生成Error::位置が非有限);
        }
        if ![力.x().値(), 力.y().値(), 力.z().値()].into_iter().all(f32::is_finite) {
            return Err(インパルスの生成Error::力が非有限);
        }
        Ok(Self { 位置, 力 })
    }

    pub fn 位置(&self) -> 位置<ワールド> {
        self.位置
    }

    pub fn 力(&self) -> 力<ワールド> {
        self.力
    }
}
