//! 登録した編集する画像1枚の資源型と、資源表世代がそれを借りた値。登録した画像は、sRGBのRGBA8で縮小段を全部持つテクスチャと、その寸法を持つ。縮小段の数は寸法から求める。
//! 作るときは、呼び出し側の区画の画素を、全画素の配列を組まずに一時のステージングの行順の位置へ直接並べ(写像は1回)、原寸の縮小段へ写し、縮小段をGPUのblitの連鎖で作り、転送の完了を待つ。
//! 作った後の画像の全部の縮小段は、画素段で読む配置(SHADER_READ_ONLY_OPTIMAL)で休む。区画の書き換えの転送も、終えたらフレームのグラフがこの配置へ戻す。

use ash::vk;

use crate::error::{レンダラーError, 編集する画像の書き換えError};
use crate::vulkan::allocator::ホスト可視メモリへ書く断片;
use crate::vulkan::gpuの装置::物理デバイス問い合わせ;
use crate::vulkan::gpuデバイス::GPUデバイス;
use crate::vulkan::texture::テクスチャ;
use crate::vulkan::transfer::ステージング経由の転送係;
use crate::編集する画像def::{編集する画像の区画, 編集する画像の寸法, 編集する画像の識別子};

/// RGBA8の1画素のバイト数。
const 画素1つのバイト数: usize = 4;

pub(crate) struct 登録した編集する画像 {
    テクスチャ: テクスチャ,
    寸法: 編集する画像の寸法,
}

impl 登録した編集する画像 {
    /// 区画の並びから縮小段を全部持つ画像を作る。区画は画像を重ならずに覆う。画像の外へ出る区画と、画素の長さの和が画像の長さと違う並びを、GPUの資源を作る前に断る。
    pub(super) fn try_from区画list(
        転送係: ステージング経由の転送係<'_>, 問い合わせ: 物理デバイス問い合わせ<'_>, 寸法: 編集する画像の寸法, 区画list: &[編集する画像の区画<'_>]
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

    /// 前提: この画像を借りた資源表世代が全部退役し、この画像へ書いたフレームのフェンスを通過した後に呼ぶ。
    pub(super) fn 破棄する(&self, device: &GPUデバイス) {
        self.テクスチャ.破棄する(device);
    }
}

/// 区画の画素の行を1つずつ、画像の全画素を行順に並べたときのその行の開始位置と組にする。
/// 前提: 区画は画像の寸法の内側にある。
fn iter区画の行の断片<'a>(区画: &編集する画像の区画<'a>, 画像の寸法: 編集する画像の寸法) -> impl Iterator<Item = ホスト可視メモリへ書く断片<'a>> {
    let 区画の行のバイト数 = toバイト数(区画.寸法().幅());
    let 画像の行のバイト数 = toバイト数(画像の寸法.幅());
    let 左のバイト数 = toバイト数(区画.位置().横());
    let 上の行 = to行の数(区画.位置().縦());
    区画
        .画素()
        .chunks_exact(区画の行のバイト数)
        .enumerate()
        .map(move |(行, 画素)| ホスト可視メモリへ書く断片::from開始位置とバイト列((上の行 + 行) * 画像の行のバイト数 + 左のバイト数, 画素))
}

// 画素の数を、RGBA8で並べたときのバイト数にする。
fn toバイト数(画素の数: u32) -> usize {
    to行の数(画素の数) * 画素1つのバイト数
}

fn to行の数(値: u32) -> usize {
    usize::try_from(値).unwrap_or_else(|_| panic!("画素の位置{値}がusizeに収まらない"))
}

/// 資源表世代が材質のセットへ結ぶために借りた、編集する画像1枚の画像とビュー。持ち主は`編集する画像の登録簿`であり、世代の退役はこれを捨てない。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct 借りた編集する画像 {
    識別子: 編集する画像の識別子,
    画像: vk::Image,
    ビュー: vk::ImageView,
}

impl 借りた編集する画像 {
    pub(super) fn from登録した画像(識別子: 編集する画像の識別子, 登録: &登録した編集する画像) -> Self {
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
