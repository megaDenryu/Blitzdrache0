//! @contract @explain シーンビュー4つのGPU時間の観測結果: 計測が終わった時点の、GPUの名前と、場面ごとの集計か計測Errorかと、検証層の有無から、合否と報告の行を答える値。
//!
//! 合格は、検証層なしのビルドで、共有のベイクを含まないフレームを1件以上測り、どの場面の測ったすべてのフレームも1フレームの上限以内だったときだけである。閾値は緩めない。
//! 失敗は名前の付いた理由で報告する。測れなかったことを合格にも空の集計にも見せない。

use blitz_design::{M不変Data, M観測結果};
use blitz_render::GPUの名前;

use super::検証層の有無def::検証層の有無;
use super::検証層の観測def::検証層の観測;
use super::計測の合否def::計測の合否;
use super::計測の終わり方def::計測の終わり方;
use blitz_editor::起動の入口::開発用の起動の結果;

/// @explain シーンビュー4つのGPU時間の観測結果とは、計測したGPUの名前と、計測の終わり方と、検証層の有無の組のことである。
#[derive(Debug, Clone)]
pub(crate) struct シーンビュー4つのGPU時間の観測結果 {
    gpu: GPUの名前,
    終わり方: 計測の終わり方,
    検証層: 検証層の有無,
}

impl M不変Data for シーンビュー4つのGPU時間の観測結果 {}
impl M観測結果 for シーンビュー4つのGPU時間の観測結果 {}

impl シーンビュー4つのGPU時間の観測結果 {
    pub(super) fn from_gpuと終わり方と検証層(gpu: GPUの名前, 終わり方: 計測の終わり方, 検証層: 検証層の有無) -> Self {
        Self { gpu, 終わり方, 検証層 }
    }

    /// @explain @contract 検証層の指摘件数を添えた合否。終了コードと最後の行は、この値から導く。検証層の指摘が1件でもあれば不合格にする。
    pub(super) fn calc合否(&self, 検証層の指摘件数: u64) -> 計測の合否 {
        self.終わり方.calc合否(検証層の観測::from有無と指摘件数(self.検証層, 検証層の指摘件数))
    }
}

impl 開発用の起動の結果 for シーンビュー4つのGPU時間の観測結果 {
    fn 合格したか(&self, 検証層の指摘件数: u64) -> bool {
        self.calc合否(検証層の指摘件数).合格したか()
    }

    fn 報告の行(&self, 検証層の指摘件数: u64) -> Vec<String> {
        let mut 行 = vec![format!("[blitz_editor] シーンビュー4つのGPU時間: GPU「{}」 検証層{:?}", self.gpu, self.検証層)];
        行.extend(self.終わり方.場面ごとの報告の行());
        行.push(self.calc合否(検証層の指摘件数).to報告の最後の行());
        行
    }
}
