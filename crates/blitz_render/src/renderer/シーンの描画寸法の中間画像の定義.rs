//! シーンの描画寸法の中間画像。シーンの描画寸法で確保し、その寸法が変わると揃って作り直す深度バッファと3Dの中間画像
//! (ポスト処理一式・局所可視性一式・時間再構成一式)の持ち主である。
//!
//! 4つを1つの型が持つのは、作り直しの条件(シーンの描画寸法が変わったこと)と寿命が同じであり、1つずつ並べて持つと
//! 寸法への追従の呼び出しを1つ足し忘れても起動は通り、寸法が変わったときだけ古い寸法の画像を読むためである。
//! 局所可視性補正と時間再構成は深度のビューを束縛するため、深度もここに置き、深度と2つの束縛が同じ世代であることをこの型が保つ。
//! 寸法を値として一緒に持つのは、即時定数と検収の寸法の照合が、確保した画像と同じ寸法を読むためである。
//!
//! 確保と作り直しと破棄は`確保と作り直し`、毎フレームの描画入力の組み立ては`描画入力の組み立て`にある。
//! 参照: `_doc/検査報告/blitz_render_renderer_まとまりとつながり_2026-10-05.md`(概念1)、`_doc/設計/ネイティブ版エディター基盤.md`の残りの作業の手順(8)

#[path = "シーンの描画寸法の中間画像の定義/描画入力の組み立て.rs"]
mod 描画入力の組み立て;
#[path = "シーンの描画寸法の中間画像の定義/確保と作り直し.rs"]
mod 確保と作り直し;

use ash::vk;

use crate::auto_exposure::自動露出の観測;
use crate::error::レンダラーエラー;
use crate::extent::シーンの描画寸法;
use crate::temporal_reconstruction::時間再構成の合成入力;
use crate::vulkan::allocator::GPU資源の確保係;
use crate::vulkan::depth::深度バッファ;
use crate::vulkan::frame::光のにじみ画像;
use crate::vulkan::local_visibility::局所可視性一式;
use crate::vulkan::post_process::ポスト処理一式;
use crate::vulkan::temporal_reconstruction::時間再構成一式;
use crate::vulkan::transfer::ステージング経由の転送係;

/// `ポスト処理`はフレーム構成にポスト処理の処理位置があるときだけ`Some`であり、HDR中間画像・光のにじみ・明るさの圧縮・自動露出の有無を1つの`Option`で束ねる。
pub(in crate::renderer) struct シーンの描画寸法の中間画像 {
    寸法: シーンの描画寸法,
    深度バッファ: 深度バッファ,
    ポスト処理: Option<ポスト処理一式>,
    局所可視性: 局所可視性一式,
    時間再構成: 時間再構成一式, // 方式に依らず動きベクトル1枚と履歴2枚を持つ(参照: `_doc/設計/時間再構成.md`「判断e」)
}

/// そのフレームの記録へ貸す中間画像のハンドル。`hdr`と`光のにじみ`はポスト処理を組む構成だけが`Some`である。
pub(in crate::renderer) struct フレームへ貸す中間画像 {
    pub(in crate::renderer) 深度画像: vk::Image,
    pub(in crate::renderer) 深度ビュー: vk::ImageView,
    pub(in crate::renderer) 動きベクトル画像: vk::Image,
    pub(in crate::renderer) 動きベクトルビュー: vk::ImageView,
    pub(in crate::renderer) hdr: Option<(vk::Image, vk::ImageView)>,
    pub(in crate::renderer) 光のにじみ: Option<光のにじみ画像>,
}

impl シーンの描画寸法の中間画像 {
    /// 中間画像を確保したシーンの描画寸法。
    pub(in crate::renderer) fn 寸法(&self) -> シーンの描画寸法 {
        self.寸法
    }

    /// シーン・粒子・空の合成が書いて読む深度の画像とビュー。進行中フレームのあいだで1枚を共有する。
    pub(in crate::renderer) fn 深度画像組(&self) -> (vk::Image, vk::ImageView) {
        (self.深度バッファ.画像, self.深度バッファ.画像ビュー)
    }

    /// そのフレームの記録へ貸す深度・動きベクトル・HDR中間画像・光のにじみの画像。
    pub(in crate::renderer) fn フレームへ貸す中間画像(&self) -> フレームへ貸す中間画像 {
        let (深度画像, 深度ビュー) = self.深度画像組();
        let (動きベクトル画像, 動きベクトルビュー) = self.時間再構成.動きベクトル画像組();
        フレームへ貸す中間画像 {
            深度画像,
            深度ビュー,
            動きベクトル画像,
            動きベクトルビュー,
            // 同じ`Option`から2つを取り出すため、片方だけが`Some`になる組み合わせを作れない。
            hdr: self.ポスト処理.as_ref().map(ポスト処理一式::hdr画像組),
            光のにじみ: self.ポスト処理.as_ref().map(ポスト処理一式::光のにじみ画像を作る),
        }
    }

    /// 照明問い合わせのセット(set3)が結ぶ、ぼかし後の局所可視度のビュー。作り直した後は結び直さないと破棄済みのビューを指す。
    pub(in crate::renderer) fn 局所可視度のぼかし後のビュー(&self) -> vk::ImageView {
        self.局所可視性.ぼかし後のビュー()
    }

    /// 履歴画像へ書き込みが届いた(提示まで到達した)フレームの後で、履歴の読み側と書き側を交代させる。
    pub(in crate::renderer) fn 提示したフレームを反映する(&mut self) {
        self.時間再構成.提示したフレームを反映する();
    }

    /// 次に描くフレームで履歴を1画素も混ぜない。無効化の条件は`_doc/設計/時間再構成.md`「判断c」が持つ。
    pub(in crate::renderer) fn 時間再構成の履歴を無効にする(&mut self) {
        self.時間再構成.履歴を無効にする();
    }

    /// 検収が焼いた時間再構成の合成入力を据える。前提: 寸法の照合と、GPUの全作業完了の待機は呼び出し元が済ませる。
    pub(in crate::renderer) fn 時間再構成の合成入力を据える(&mut self, 確保係: &GPU資源の確保係<'_>, 合成入力: &時間再構成の合成入力) -> Result<(), レンダラーエラー> {
        self.時間再構成.合成入力を据える(確保係, 合成入力)
    }

    /// GPU上の自動露出の中身。ポスト処理を組まない構成では自動露出の資源が無いため`None`を返す。前提: GPUの全作業完了の待機は呼び出し元が済ませる。
    pub(in crate::renderer) fn 自動露出の観測を読み戻す(&self, 転送係: ステージング経由の転送係<'_>) -> Result<Option<自動露出の観測>, レンダラーエラー> {
        self.ポスト処理.as_ref().map(|ポスト処理| ポスト処理.自動露出の観測を読み戻す(転送係)).transpose()
    }
}
