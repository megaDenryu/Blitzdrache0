//! シーン描画発行の整列の回帰テストが共有する準備。検査は`ジオメトリ入力`そのものでなく整列鍵の上で行う。並べ替えの規則が鍵の全順序だけで決まるためである。

use ash::vk;

use crate::renderer::描画束置き場def::シーン描画資源def::描画発行受け皿::sort::シーン発行の整列鍵;
use crate::vulkan::pipeline::色パスの深度状態;
use crate::vulkan::パイプライン台帳::{パイプラインキー, 描画先の一意化, 照明束縛レイアウト};
use crate::vulkan::材質変種::材質変種キー;
use crate::vulkan::材質資源表::大域材質ID;

/// 検査用の発行。整列鍵と、積んだ順を見分けるための通し番号を持つ。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in crate::テストツール) struct 検査用発行 {
    pub(in crate::テストツール) 材質番号: u64,
    pub(in crate::テストツール) 通し番号: usize,
}

fn シーンのキー() -> パイプラインキー {
    パイプラインキー::シーン {
        描画先: 描画先の一意化::色と深度へ描く(vk::Format::R8G8B8A8_UNORM, vk::Format::D32_SFLOAT, vk::SampleCountFlags::TYPE_1),
        材質変種: 材質変種キー::標準金属粗さPBRの不透明両面,
        照明束縛: 照明束縛レイアウト::直接光と多段影,
        深度状態: 色パスの深度状態::より近いものを描いて書く,
    }
}

pub(in crate::テストツール) fn 鍵(発行: &検査用発行) -> シーン発行の整列鍵 {
    シーン発行の整列鍵::new(シーンのキー(), 大域材質ID::new(発行.材質番号))
}

pub(in crate::テストツール) fn 積む(材質番号一覧: &[u64]) -> Vec<検査用発行> {
    材質番号一覧.iter().enumerate().map(|(通し番号, 材質番号)| 検査用発行 { 材質番号: *材質番号, 通し番号 }).collect()
}

pub(in crate::テストツール) fn 材質番号の並び(一覧: &[検査用発行]) -> Vec<u64> {
    一覧.iter().map(|発行| 発行.材質番号).collect()
}
