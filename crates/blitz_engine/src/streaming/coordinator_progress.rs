//! @explain @contract 1フレームの調停で実際に起きた読込・準備完了・解除と、そのフレームの予算判定。
//! いずれもそのフレームで観測できた事実だけを持ち、将来の見込みや未着手の予定は持たない。
//! 中身を読めなかったチャンクは読めなかった事由(複製も比較もできない誤りの値)を持つため、進行は複製も比較もしない。

use crate::チャンク座標;

use super::{ストリーミングメモリ量def::ストリーミングメモリ量, ストリーミング予算結果def::予算判定, 中身を読めなかったチャンクdef::中身を読めなかったチャンク};

#[derive(Debug)]
pub struct ストリーミング進行 {
    pub(super) 読込開始list: Vec<チャンク座標>,
    pub(super) 準備完了一覧: Vec<チャンク座標>,
    pub(super) 中身を読めなかったチャンクlist: Vec<中身を読めなかったチャンク>,
    pub(super) cpuデータ破棄一覧: Vec<チャンク座標>,
    pub(super) gpu資源解除待ち一覧: Vec<チャンク座標>,
    pub(super) 使用量: ストリーミングメモリ量,
    pub(super) 台帳登録数: usize,
    pub(super) 判定: 予算判定,
}

impl ストリーミング進行 {
    /// @explain ディスク読込を開始した順。中心優先の順序をそのまま保つ。
    pub fn 読込開始list(&self) -> &[チャンク座標] {
        &self.読込開始list
    }

    /// @explain 読込が完了してCPU側に載った順。
    pub fn 準備完了一覧(&self) -> &[チャンク座標] {
        &self.準備完了一覧
    }

    /// @explain @contract 準備完了一覧のうち、中身のファイルを読めずに地形だけで準備済みになった座標と事由。座標の小さい順であり、1つの座標は準備完了したフレームに1回だけ載る。
    pub fn 中身を読めなかったチャンクlist(&self) -> &[中身を読めなかったチャンク] {
        &self.中身を読めなかったチャンクlist
    }

    /// @explain 必要でなくなったためCPUデータを捨てた座標。
    pub fn cpuデータ破棄一覧(&self) -> &[チャンク座標] {
        &self.cpuデータ破棄一覧
    }

    /// @explain @contract GPU資源の解除待ちへ移した座標。呼出し側はGPU資源を解放してから`try_gpu資源の解除を報告する`を呼ぶ。
    pub fn gpu資源解除待ち一覧(&self) -> &[チャンク座標] {
        &self.gpu資源解除待ち一覧
    }

    /// @explain このフレームの反映と回収を終えた時点で台帳が導出したRAM・VRAM使用量。
    pub fn 使用量(&self) -> ストリーミングメモリ量 {
        self.使用量
    }

    /// @explain 台帳が管理しているチャンクの件数。読込待ちから解除待ちまでのすべての状態を含む。
    pub fn 台帳登録数(&self) -> usize {
        self.台帳登録数
    }

    pub fn 判定(&self) -> &予算判定 {
        &self.判定
    }

    /// @explain @purpose 報告する値があるフレームか。上限超過を事象に含めるのは、退避対象が無いまま超過が続く状態を無報告で沈めないためである。
    pub fn 事象があるか(&self) -> bool {
        !self.読込開始list.is_empty() || !self.準備完了一覧.is_empty() || !self.cpuデータ破棄一覧.is_empty() || !self.gpu資源解除待ち一覧.is_empty() || matches!(self.判定, 予算判定::使用量超過による退避 { .. })
    }
}
