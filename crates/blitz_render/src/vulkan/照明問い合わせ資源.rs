//! 照明問い合わせのセット(set3)の資源の所有者。進行中フレームスロットごとに、ヘッダの定数バッファ・
//! 方向光レコード列・局所光レコード列・ディスクリプタセットを1組ずつ持つ。
//!
//! スロットごとに分けるのは、単一のセットを毎フレーム上書きするとGPUが読んでいる最中のバッファを書き換えるためである。
//! 書けるのはそのスロットのフェンスを通過した後だけであり、描画はそのスロットのセットをパスごとに1回束縛する
//! (参照: `_doc/設計/GPU資源束縛の分離と索引化.md`「段階導入」の段5)。
//! 多段シャドウマップは束縛先が変わらない固定資源のため、全スロットのセットが同じ画像を生成時に1度だけ結ぶ。
//! `束縛レイアウト`はこのセットが宣言した選択肢であり、遠方環境の3つの画像を結ぶかどうかをこの値だけが決める。

#[path = "照明問い合わせ資源/capacity.rs"]
pub(crate) mod capacity;
#[path = "照明問い合わせ資源/create.rs"]
mod create;
#[path = "照明問い合わせ資源/pack.rs"]
pub(crate) mod pack;
#[path = "照明問い合わせ資源/クラスタ格子の読み戻し.rs"]
mod クラスタ格子の読み戻し;
#[path = "照明問い合わせ資源/クラスタ格子の資源.rs"]
mod クラスタ格子の資源;
#[path = "照明問い合わせ資源/クラスタ選別の束縛.rs"]
mod クラスタ選別の束縛;
#[path = "照明問い合わせ資源/スロット資源def.rs"]
mod スロット資源def;
#[path = "照明問い合わせ資源/ヘッダのバイト列.rs"]
pub(crate) mod ヘッダのバイト列;
#[path = "照明問い合わせ資源/局所光のバイト列.rs"]
pub(crate) mod 局所光のバイト列;
#[path = "照明問い合わせ資源/局所光の並び.rs"]
pub(crate) mod 局所光の並び;
#[path = "照明問い合わせ資源/局所光レコード内容def.rs"]
pub(crate) mod 局所光レコード内容def;
#[path = "照明問い合わせ資源/局所可視度の束縛.rs"]
mod 局所可視度の束縛;
#[path = "照明問い合わせ資源/方向光のバイト列.rs"]
pub(crate) mod 方向光のバイト列;
#[path = "照明問い合わせ資源/方向光レコード内容def.rs"]
pub(crate) mod 方向光レコード内容def;
#[path = "照明問い合わせ資源/書き換えバッファ.rs"]
mod 書き換えバッファ;
#[path = "照明問い合わせ資源/照明問い合わせヘッダ内容def.rs"]
pub(crate) mod 照明問い合わせヘッダ内容def;
#[path = "照明問い合わせ資源/遠方環境の束縛.rs"]
mod 遠方環境の束縛;

#[cfg(test)]
#[path = "照明問い合わせ資源/record_byte_read.rs"]
mod record_byte_read;
#[cfg(test)]
#[path = "照明問い合わせ資源/シェーダーの構造体tests.rs"]
mod シェーダーの構造体tests;
#[cfg(test)]
#[path = "照明問い合わせ資源/局所光のレイアウトtests.rs"]
mod 局所光のレイアウトtests;
#[cfg(test)]
#[path = "照明問い合わせ資源/方向光のレイアウトtests.rs"]
mod 方向光のレイアウトtests;
#[cfg(test)]
#[path = "照明問い合わせ資源/梱包tests.rs"]
mod 梱包tests;

use ash::vk;

use crate::error::レンダラーError;
use crate::vulkan::allocator::GPU資源の確保係;
use crate::vulkan::descriptor::照明問い合わせのセット::遠方環境の束縛::遠方環境を読むサンプラー;
use crate::vulkan::descriptor::{シーンセットレイアウト, 照明問い合わせのディスクリプタプール};
use crate::vulkan::sync::フレームスロット添字;
use crate::vulkan::{gpuデバイス::GPUデバイス, パイプライン台帳::照明束縛レイアウト, 影の資源の組::影の資源の組};
use {pack::照明問い合わせのバイト列, スロット資源def::スロット資源};

pub(crate) use 照明問い合わせヘッダ内容def::{ヘッダの間接照明, 照明問い合わせヘッダ内容};
pub(crate) use {局所光の並び::局所光レコードList, 局所光レコード内容def::局所光レコード内容, 方向光レコード内容def::方向光レコード内容};

pub(crate) struct 照明問い合わせ資源束 {
    pool: 照明問い合わせのディスクリプタプール,
    スロット一覧: Vec<スロット資源>,
    束縛レイアウト: 照明束縛レイアウト,                   // このセットが宣言した選択肢
    遠方環境サンプラー: Option<遠方環境を読むサンプラー>, // 遠方環境の選択肢のときだけ持つ、3つの画像を読む固定サンプラー
}

impl 照明問い合わせ資源束 {
    pub(crate) fn try_new(確保係: &GPU資源の確保係<'_>, レイアウト: &シーンセットレイアウト, 影の資源: 影の資源の組<'_>) -> Result<Self, レンダラーError> {
        create::try_照明問い合わせ資源束を生成する(確保係, レイアウト, 影の資源)
    }

    /// 注意: 呼び出し元はこのスロットの描画完了フェンスを待ってから呼ぶ(renderer/uniform_write.rsの経路)。
    pub(crate) fn try_スロットへ書き込む(
        &self,
        device: &ash::Device,
        フレーム添字: フレームスロット添字,
        ヘッダ: &照明問い合わせヘッダ内容,
        方向光一覧: &[方向光レコード内容],
        局所光一覧: &局所光レコードList,
    ) -> Result<(), レンダラーError> {
        let バイト列: 照明問い合わせのバイト列 = 照明問い合わせのバイト列::try_fromヘッダとレコード一覧(ヘッダ, 方向光一覧, 局所光一覧)?;
        self.スロット一覧[フレーム添字.配列添字()].try_書き込む(device, &バイト列)
    }

    pub(crate) fn セット(&self, フレーム添字: フレームスロット添字) -> vk::DescriptorSet {
        self.スロット一覧[フレーム添字.配列添字()].セット.セットのハンドル()
    }

    /// 注意: プールの破棄がセットの解放を暗黙に行う。バッファは確保の逆順に破棄する。
    /// 前提: レンダラー全体の破棄順は renderer/destroy.rs が持ち、この束はその1段として呼ばれる(GPU待機済み)。
    pub(crate) fn 破棄する(&self, device: &GPUデバイス) {
        if let Some(サンプラー) = &self.遠方環境サンプラー {
            サンプラー.破棄する(device);
        }
        for スロット in self.スロット一覧.iter().rev() {
            スロット.破棄する(device);
        }
        self.pool.破棄する(device);
    }
}
