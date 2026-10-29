//! メインのウインドウの位置と大きさ: OSから受けた位置と大きさと、保存した物理画素の値を同じ型で扱う。

use winit::dpi::{PhysicalPosition, PhysicalSize};

/// メインのウインドウの位置と大きさとは、メインのウインドウの外側の左上の角の画面の上の位置と、中の大きさの組のことである。どちらも物理画素で測る。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct メインのウインドウの位置と大きさ {
    外側の左上: PhysicalPosition<i32>,
    中の大きさ: PhysicalSize<u32>,
}

impl メインのウインドウの位置と大きさ {
    /// 外側の左上の角の位置と、中の大きさから作る。
    pub(crate) fn new(外側の左上: PhysicalPosition<i32>, 中の大きさ: PhysicalSize<u32>) -> Self {
        Self { 外側の左上, 中の大きさ }
    }

    /// 物理画素で測った左上の2成分と中の大きさの2成分から作る。保存の形の版によらず同じ変換を使う。
    pub(crate) fn from物理画素(外側の左上: [i32; 2], 中の大きさ: [u32; 2]) -> Self {
        Self::new(PhysicalPosition::new(外側の左上[0], 外側の左上[1]), PhysicalSize::new(中の大きさ[0], 中の大きさ[1]))
    }

    /// 外側の左上の角の、画面の上の位置。
    pub(crate) fn 外側の左上(&self) -> PhysicalPosition<i32> {
        self.外側の左上
    }

    /// 中の大きさ。
    pub(crate) fn 中の大きさ(&self) -> PhysicalSize<u32> {
        self.中の大きさ
    }
}
