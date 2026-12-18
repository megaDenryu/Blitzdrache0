//! @explain @purpose @contract 照明問い合わせのセットを取り出すディスクリプタプールと、その件数の決め方。触れるのはプール1つだけであり、
//! セットへ何を結ぶかは知らない。
//!
//! 件数を進行中フレームスロットの数から導くのは、スロットごとに1つのセットを持つ設計だからである。
//! 件数がスロット数へ追従しないと、スロットを増やしたときに割り当てが実行時に失敗する。

use ash::vk;

use crate::error::レンダラーError;
use crate::vulkan::allocator::GPU資源の確保係;
use crate::vulkan::パイプライン台帳::照明束縛レイアウト;

/// @explain 1つのセットが持つディスクリプタの件数。サンプラー付きの画像は多段影と点光源の影の2つに遠方環境の選択肢の3つ
/// (拡散照度・鏡面畳込み・反射率積分表)が加わり、ヘッダの定数バッファ1つとストレージバッファ4つ
/// (方向光レコード列・局所光レコード列・クラスタ格子・クラスタ光添字列)が続く。
/// サンプラーを持たない画像は局所可視度の1つであり、こちらは選択肢によらず必ず在る。
pub(super) struct セット1つの件数 {
    pub(super) サンプラー付き画像: u32,
    pub(super) サンプラー無し画像: u32,
    pub(super) 定数バッファ: u32,
    pub(super) ストレージバッファ: u32,
}

/// @explain @purpose 束縛レイアウトの選択肢ごとの件数。宣言する束縛と件数を1つの判定から導き、プールだけが古くなることを防ぐ。
pub(super) fn セットあたりの件数(束縛レイアウト: 照明束縛レイアウト) -> セット1つの件数 {
    let 遠方環境の画像 = if 束縛レイアウト.遠方環境の画像を結ぶか() { 3 } else { 0 };
    セット1つの件数 {
        サンプラー付き画像: 2 + 遠方環境の画像,
        サンプラー無し画像: 1,
        定数バッファ: 1,
        ストレージバッファ: 4,
    }
}

pub(super) fn toスロット数のu32(スロット数: usize) -> u32 {
    u32::try_from(スロット数).unwrap_or_else(|_| panic!("進行中フレーム数がu32に収まらない"))
}

/// @explain @contract @coupled 進行中フレームスロットの数だけ照明問い合わせのセットを取り出せるプールを所有する資源型。
///
/// 注意: `Drop`を持たない。破棄の順番は照明問い合わせ資源束が決め、プールの破棄がセットの解放を暗黙に行う。
pub(crate) struct 照明問い合わせのディスクリプタプール(vk::DescriptorPool);

impl 照明問い合わせのディスクリプタプール {
    pub(crate) fn try_確保する(確保係: &GPU資源の確保係<'_>, スロット数: usize, 束縛レイアウト: 照明束縛レイアウト) -> Result<Self, レンダラーError> {
        let スロット数 = toスロット数のu32(スロット数);
        let 件数の組 = セットあたりの件数(束縛レイアウト);
        let プールサイズ一覧 = [
            種別ごとのプールサイズ(vk::DescriptorType::COMBINED_IMAGE_SAMPLER, 件数の組.サンプラー付き画像 * スロット数),
            種別ごとのプールサイズ(vk::DescriptorType::SAMPLED_IMAGE, 件数の組.サンプラー無し画像 * スロット数),
            種別ごとのプールサイズ(vk::DescriptorType::UNIFORM_BUFFER, 件数の組.定数バッファ * スロット数),
            種別ごとのプールサイズ(vk::DescriptorType::STORAGE_BUFFER, 件数の組.ストレージバッファ * スロット数),
        ];
        let create_info = vk::DescriptorPoolCreateInfo::default().max_sets(スロット数).pool_sizes(&プールサイズ一覧);
        // @safety 安全性: 論理デバイスは生成済みで有効。create_infoは本メソッド内で構築した値のみを参照する。
        Ok(Self(unsafe { 確保係.論理デバイス().create_descriptor_pool(&create_info, None)? }))
    }

    pub(crate) fn プールのハンドル(&self) -> vk::DescriptorPool {
        self.0
    }

    /// @contract 前提: 呼び出し元はGPU側の使用完了を保証する。
    pub(crate) fn 破棄する(&self, device: &ash::Device) {
        // @safety 安全性: プールはSelfが唯一の所有者であり、破棄がセットの解放を暗黙に行う。
        unsafe { device.destroy_descriptor_pool(self.0, None) };
    }
}

fn 種別ごとのプールサイズ(種別: vk::DescriptorType, 数: u32) -> vk::DescriptorPoolSize {
    vk::DescriptorPoolSize::default().ty(種別).descriptor_count(数)
}
