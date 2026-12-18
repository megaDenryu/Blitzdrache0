//! @explain @purpose @see 時間再構成の資源一式。担当するのは、世界が宣言した時間再構成方式をGPU側で保ち、画面と同じ寸法の画像(今のフレームの色1枚と動きベクトル1枚と履歴の2組)とパスの実体を確保して毎フレームのパスへ渡す入力を答えることである。
//!
//! 方式が使わないの世界でも今のフレームの色と動きベクトルと履歴の色と奥行きを確保するのは、確保するかどうかを方式で分けると、シーン描画のパイプラインが宣言するカラー添付の枚数が世界ごとに変わり、パイプラインの一致条件が1つ増えるためである。動きベクトルは方式に依らず毎フレーム書く。方式で分かれるのは、時間再構成のパスを積むかどうかと、履歴画像へ初期値を書き込むかどうかと、履歴の覆いの割合の画像を持つかどうかである(`参照: _doc/設計/時間再構成.md`「判断e」)。
//! 履歴の覆いの割合の画像は、方式が履歴混合で、かつ視点ごとの描画資源が背景の色で塗る視点を受け取るときだけ持つ(`時間再構成の履歴の組Kind`)。
//!
//! `合成入力の注入`は検収が合成入力を持たせた実行だけが持ち、本番の起動では転送パスを1本も積まない。
//! 視点ごとに持つのは画像とセットと標本器だけである。パイプラインは全視点で共有し、レンダラーが`時間再構成の履歴の組ごとのパイプライン`として持つ。視点の中間画像の寸法が変わるたびにパイプラインを作り直さないためである。

#[path = "時間再構成の資源def/assemble.rs"]
mod assemble;
#[path = "時間再構成の資源def/bind.rs"]
mod bind;
#[path = "時間再構成の資源def/descriptor.rs"]
mod descriptor;
#[path = "時間再構成の資源def/fill.rs"]
mod fill;
#[path = "時間再構成の資源def/images.rs"]
mod images;
#[path = "時間再構成の資源def/injection.rs"]
mod injection;
#[path = "時間再構成の資源def/input.rs"]
mod input;
#[path = "時間再構成の資源def/pipeline.rs"]
mod pipeline;
#[path = "時間再構成の資源def/setting.rs"]
mod setting;
#[path = "時間再構成の資源def/履歴の状態def.rs"]
mod 履歴の状態def;
#[path = "時間再構成の資源def/履歴の組def.rs"]
mod 履歴の組def;
#[path = "時間再構成の資源def/履歴の組ごとのパイプラインdef.rs"]
mod 履歴の組ごとのパイプラインdef;

use ash::vk;

use crate::error::レンダラーError;
use crate::vulkan::allocator::GPU資源の確保係;
use crate::vulkan::frame::画像とビュー;
use crate::vulkan::gpuデバイス::GPUデバイス;
use crate::vulkan::transfer::転送実行環境;
use crate::時間再構成::時間再構成の描画設定;

pub(crate) use images::動きベクトルの形式;
pub(crate) use injection::{合成入力の書き戻し先, 合成入力の注入入力};
pub(crate) use input::{履歴の画像とビューの組, 時間再構成の描画入力};
pub(crate) use 履歴の組def::時間再構成の履歴の組Kind;
pub(crate) use 履歴の組ごとのパイプラインdef::時間再構成の履歴の組ごとのパイプライン;

pub(crate) struct 時間再構成の資源 {
    画像組: images::時間再構成の画像組,
    ディスクリプタ: descriptor::時間再構成のディスクリプタ,
    標本器: vk::Sampler, // 履歴を写し戻した位置で参照するための線形補間の標本器
    履歴の状態: 履歴の状態def::履歴の状態,
    合成入力の注入: Option<injection::合成入力の注入>, // 検収が合成入力を持たせた実行だけ`Some`
    設定: 時間再構成の描画設定,
}

/// @contract 生成のときと寸法へ追従したときで別々になりうる値の組。画面寸法と深度のビューは必ず同じ世代のものである。
#[derive(Clone, Copy)]
pub(crate) struct 画面の入力 {
    pub(crate) 寸法: vk::Extent2D,
    pub(crate) 深度ビュー: vk::ImageView,
}

impl 時間再構成の資源 {
    /// @explain `履歴の組`は、レンダラーの時間再構成方式と視点ごとの描画資源の作り方から呼び出し元が決める(レンダラーの`型を消した視点ごとの描画資源の作り方::to時間再構成の履歴の組`)。
    pub(crate) fn try_new(
        確保係: &GPU資源の確保係<'_>, 転送環境: &転送実行環境, 設定: 時間再構成の描画設定, 画面: 画面の入力, 履歴の組: 時間再構成の履歴の組Kind
    ) -> Result<Self, レンダラーError> {
        let device = 確保係.論理デバイス();
        let 画像組 = images::時間再構成の画像組::try_new(確保係, 画面.寸法, 履歴の組)?;
        let 一式 = assemble::try_組み上げる(確保係, 設定, 画像組)?;
        if let Err(エラー) = 一式.try_履歴の初期値を書く(転送環境, &一式.画像組) {
            一式.破棄する(device);
            return Err(エラー);
        }
        一式.資源を束縛する(device, 画面.深度ビュー);
        Ok(一式)
    }

    /// @purpose 履歴を読むパスが1本も積まれない方式では、確保した履歴の2組の中身を誰も読まないため書き込まない。対象の画像組を引数で受けるのは、寸法追従が古い組を持ったまま新しい組へ書くためである。
    pub(super) fn try_履歴の初期値を書く(&self, 転送環境: &転送実行環境, 画像組: &images::時間再構成の画像組) -> Result<(), レンダラーError> {
        if !self.設定.方式.履歴画像を読むパスが積まれるか() {
            return Ok(());
        }
        fill::try_履歴を零で埋める(転送環境, 画像組)
    }

    /// @explain @purpose シーン描画と空のパスが第2のカラー添付として書く動きベクトル画像。方式に依らず毎フレーム書くため、有無を`Option`で表さない。
    pub(crate) fn 動きベクトル画像組(&self) -> 画像とビュー {
        画像とビュー::new(self.画像組.動きベクトル.画像, self.画像組.動きベクトル.画像ビュー)
    }

    pub(crate) fn 破棄する(&self, device: &GPUデバイス) {
        if let Some(注入) = &self.合成入力の注入 {
            注入.破棄する(device);
        }
        self.ディスクリプタ.破棄する(device);
        // @safety 安全性: 標本器はSelfが唯一の所有者であり、破棄時点でGPU側の使用がdevice_wait_idle済みであることを呼び出し元が保証する。
        unsafe { device.destroy_sampler(self.標本器, None) };
        self.画像組.破棄する(device);
    }
}
