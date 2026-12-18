//! @explain @contract 登録済みの編集する画像1枚の資源型と、資源表世代が参照する値。登録済みの画像は、sRGBのRGBA8で縮小段を全部持つテクスチャと、その寸法を持つ。縮小段の数は寸法から求める。
//! 作るときは、呼び出し側の区画の画素を、全画素の配列を組まずに一時的なステージングバッファの行順の位置へ直接並べ(写像は1回)、原寸の縮小段へ写し、縮小段をGPUの縮小コピー(vkCmdBlitImage)の連鎖で作り、転送の完了を待つ。
//! 作った後の画像の全部の縮小段は、画素段で読む配置(SHADER_READ_ONLY_OPTIMAL)で待機する。区画の書き換えの転送も、終えたらフレームのグラフがこの配置へ戻す。

use ash::vk;

use super::登録する区画の重なりの確認;
use super::縮小段の読み戻し;
use crate::error::{レンダラーError, 編集する画像の書き換えError};
use crate::vulkan::allocator::{GPU資源の確保係, ホスト可視メモリへ書く断片};
use crate::vulkan::gpuの装置::物理デバイス問い合わせ;
use crate::vulkan::gpuデバイス::GPUデバイス;
use crate::vulkan::texture::テクスチャ;
use crate::vulkan::transfer::{ステージング経由の転送係, 転送実行環境};
use crate::編集する画像def::{編集する画像の区画, 編集する画像の寸法, 編集する画像の縮小段, 編集する画像の識別子};

/// @explain RGBA8の1画素のバイト数。
const 画素1つのバイト数: usize = 4;

pub(crate) struct 登録済みの編集する画像 {
    テクスチャ: テクスチャ,
    寸法: 編集する画像の寸法,
}

impl 登録済みの編集する画像 {
    /// @contract @explain 区画の並びから縮小段を全部持つ画像を作る。区画は画像を重ならずに覆う。画像の外へ出る区画と、画素の長さの和が画像の長さと違う並びと、重なる区画を持つ並びを、GPUの資源を作る前に断る。
    pub(super) fn try_from区画list(
        転送係: ステージング経由の転送係<'_>, 問い合わせ: 物理デバイス問い合わせ<'_>, 寸法: 編集する画像の寸法, 区画list: &[編集する画像の区画]
    ) -> Result<Self, レンダラーError> {
        if let Some(外の区画) = 区画list.iter().find(|区画| !区画.画像の内側か(寸法)) {
            return Err(編集する画像の書き換えError::登録する区画が画像の外へ出る {
                位置: 外の区画.位置(),
                区画の寸法: 外の区画.寸法(),
                画像の寸法: 寸法,
            }
            .into());
        }
        let 画素の長さの和: usize = 区画list.iter().map(|区画| 区画.画素().len()).sum();
        if 画素の長さの和 != 寸法.rgba8のバイト数() {
            return Err(編集する画像の書き換えError::画素の長さが寸法と違う {
                寸法の長さ: 寸法.rgba8のバイト数(),
                渡した長さ: 画素の長さの和,
            }
            .into());
        }
        登録する区画の重なりの確認::try_重ならないことを確かめる(区画list)?;
        let 断片list = 区画list.iter().flat_map(|区画| iter区画の行の断片(区画, 寸法));
        let ステージング = 転送係.確保係().try_ホスト可視バッファを確保して断片を書き込む(寸法.rgba8のバイト数(), 断片list, vk::BufferUsageFlags::TRANSFER_SRC)?;
        let 結果 = テクスチャ::try_from原寸の画素を置いたバッファ(転送係, 問い合わせ, 寸法.幅(), 寸法.高さ(), ステージング.バッファのハンドル());
        ステージング.破棄する(転送係.論理デバイス());
        Ok(Self { テクスチャ: 結果?, 寸法 })
    }

    pub(super) fn 寸法(&self) -> 編集する画像の寸法 {
        self.寸法
    }

    pub(super) fn 画像(&self) -> vk::Image {
        self.テクスチャ.画像のハンドル()
    }

    pub(super) fn ビュー(&self) -> vk::ImageView {
        self.テクスチャ.image_view
    }

    /// @explain @contract 検収の口: この画像の1つの縮小段の全体を、行順のRGBA8で読み戻す。前提: 呼び出し元がGPUの全作業の完了を待っている。
    pub(super) fn try_縮小段を読み戻す(&self, 確保係: &GPU資源の確保係<'_>, 転送環境: &転送実行環境, 縮小段: 編集する画像の縮小段) -> Result<Vec<u8>, レンダラーError> {
        縮小段の読み戻し::try_縮小段を読み戻す(確保係, 転送環境, self.画像(), self.寸法, 縮小段)
    }

    /// @contract 前提: この画像を借りた資源表世代が全部退役し、この画像へ書いたフレームのフェンスを通過した後に呼ぶ。
    pub(super) fn 破棄する(&self, device: &GPUデバイス) {
        self.テクスチャ.破棄する(device);
    }
}

/// @explain @contract 区画の画素の行を1つずつ、画像の全画素を行順に並べたときのその行の開始位置と組にする。
/// 前提: 区画は画像の寸法の内側にある。
fn iter区画の行の断片<'a>(区画: &'a 編集する画像の区画, 画像の寸法: 編集する画像の寸法) -> impl Iterator<Item = ホスト可視メモリへ書く断片<'a>> {
    let 区画の行のバイト数 = toバイト数(区画.寸法().幅());
    let 画像の行のバイト数 = toバイト数(画像の寸法.幅());
    let 左のバイト数 = toバイト数(区画.位置().横());
    let 上の行 = to_usize(区画.位置().縦());
    区画
        .画素()
        .chunks_exact(区画の行のバイト数)
        .enumerate()
        .map(move |(行, 画素)| ホスト可視メモリへ書く断片::from開始位置とバイト列((上の行 + 行) * 画像の行のバイト数 + 左のバイト数, 画素))
}

// @explain 画素の数を、RGBA8で並べたときのバイト数にする。
fn toバイト数(画素の数: u32) -> usize {
    to_usize(画素の数) * 画素1つのバイト数
}

fn to_usize(値: u32) -> usize {
    usize::try_from(値).unwrap_or_else(|_| panic!("画素の位置{値}がusizeに収まらない"))
}

/// @explain @contract 資源表世代が材質のセットへ結ぶために参照する、編集する画像1枚の画像とビュー。持ち主は`編集する画像の登録簿`であり、世代の退役はこれを捨てない。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct 編集する画像の参照 {
    識別子: 編集する画像の識別子,
    画像: vk::Image,
    ビュー: vk::ImageView,
}

impl 編集する画像の参照 {
    pub(super) fn from登録済みの編集する画像(識別子: 編集する画像の識別子, 登録: &登録済みの編集する画像) -> Self {
        Self {
            識別子,
            画像: 登録.画像(),
            ビュー: 登録.ビュー(),
        }
    }

    pub(crate) fn 識別子(self) -> 編集する画像の識別子 {
        self.識別子
    }

    pub(crate) fn 画像(self) -> vk::Image {
        self.画像
    }

    pub(crate) fn ビュー(self) -> vk::ImageView {
        self.ビュー
    }
}
