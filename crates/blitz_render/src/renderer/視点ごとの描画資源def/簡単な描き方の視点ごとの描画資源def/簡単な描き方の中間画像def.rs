//! @explain @purpose @coupled @contract @see 簡単な描き方の中間画像。簡単な描き方の視点が描く寸法で確保し、その寸法が変わると揃って作り直す深度と色の画像と、色の画像を結んだ仕上げのセットと、3Dの絵を残しておく視点だけが持つ残しておく3Dの絵の持ち主である。
//!
//! 4つを1つの型が持つのは、作り直しの条件(描く寸法が変わったこと)と寿命が同じであり、仕上げのセットが色の画像を結んでいるためである。寸法を変えるときは、この型をまるごと新しい寸法で作り、古い方を破棄待ちの列へ預ける。
//! 色の画像と深度の形式は完全な描き方と同じHDR中間画像と深度の形式であり、粒子と重ね描きのパイプラインをそのまま使えるようにする。
//! 完全な描き方の中間画像が持つ後処理・局所可視性・時間再構成の資源を持たない(参照: `_doc/設計/映し方と描き方の実装の設計.md`「2.4 簡単な描き方と完全な描き方の境目」)。
//! 前提: 破棄は、この中間画像を使った送信がGPUで終わったことを呼び出し元が保証してから呼ぶ。

use ash::vk;

use crate::error::レンダラーError;
use crate::extent::シーンの描画寸法;
use crate::renderer::一フレームの描画::描くウインドウdef::この描画での3dの絵def::{この描画での3Dの絵, 残しておく絵への書き込み};
use crate::renderer::視点ごとの描画資源def::視点の3Dの絵の残し方;
use crate::vulkan::allocator::GPU資源の確保係;
use crate::vulkan::depth::深度バッファ;
use crate::vulkan::frame::画像とビュー;
use crate::vulkan::gpuデバイス::GPUデバイス;
use crate::vulkan::hdrターゲット::HDRターゲット;
use crate::vulkan::残しておく3dの絵def::{残しておく3Dの絵, 残しておく3Dの絵の画像組};
use crate::vulkan::簡単な描き方の資源::{仕上げのセット, 簡単な描き方の資源};

pub(in crate::renderer) struct 簡単な描き方の中間画像の材料<'a> {
    pub(in crate::renderer) 寸法: シーンの描画寸法,
    pub(in crate::renderer) 簡単な描き方: &'a 簡単な描き方の資源, // 仕上げのセットのレイアウトとサンプラーを持つ共有の資源
    pub(in crate::renderer) 提示画像の形式: vk::Format,           // 残しておく3Dの絵の形式
    pub(in crate::renderer) 残し方: 視点の3Dの絵の残し方,
}

pub(in crate::renderer) struct 簡単な描き方の中間画像 {
    寸法: シーンの描画寸法,
    深度バッファ: 深度バッファ,
    色の画像: HDRターゲット,                    // 簡単な陰影と粒子が描き、仕上げが標本する
    仕上げのセット: 仕上げのセット,             // 色の画像を結んだ、仕上げのパスのセット
    残しておく3dの絵: Option<残しておく3Dの絵>, // 3Dの絵を残しておく視点だけが`Some`
}

impl 簡単な描き方の中間画像 {
    /// @explain 深度・色の画像・仕上げのセット・残しておく3Dの絵の順に作る。途中で失敗したら、そこまでに作ったものを破棄してから返す。
    pub(in crate::renderer) fn try_new(確保係: &GPU資源の確保係<'_>, 材料: 簡単な描き方の中間画像の材料<'_>) -> Result<Self, レンダラーError> {
        let device = 確保係.論理デバイス();
        let 範囲 = 材料.寸法.to_vulkanの範囲();
        let 深度バッファ = 深度バッファ::try_new(確保係, 範囲)?;
        let 色の画像 = HDRターゲット::try_new(確保係, 範囲).inspect_err(|_| 深度バッファ.破棄する(device))?;
        let 仕上げのセット = 材料.簡単な描き方.try_仕上げのセットを作る(device, 色の画像.画像ビュー).inspect_err(|_| {
            色の画像.破棄する(device);
            深度バッファ.破棄する(device);
        })?;
        let mut 中間画像 = Self {
            寸法: 材料.寸法,
            深度バッファ,
            色の画像,
            仕上げのセット,
            残しておく3dの絵: None,
        };
        if 材料.残し方 == 視点の3Dの絵の残し方::残しておく {
            match 残しておく3Dの絵::try_new(確保係, 範囲, 材料.提示画像の形式) {
                Ok(絵) => 中間画像.残しておく3dの絵 = Some(絵),
                Err(エラー) => {
                    中間画像.破棄する(device);
                    return Err(エラー);
                }
            }
        }
        Ok(中間画像)
    }

    /// @explain 中間画像を確保した寸法。
    pub(in crate::renderer) fn 寸法(&self) -> シーンの描画寸法 {
        self.寸法
    }

    /// @explain 簡単な陰影が書き、粒子と重ね描きが読む深度。
    pub(in crate::renderer) fn 深度(&self) -> 画像とビュー {
        画像とビュー::new(self.深度バッファ.画像, self.深度バッファ.画像ビュー)
    }

    /// @explain 簡単な陰影と粒子が描き、仕上げが標本する色の画像。
    pub(in crate::renderer) fn 色の画像(&self) -> 画像とビュー {
        画像とビュー::new(self.色の画像.画像, self.色の画像.画像ビュー)
    }

    /// @explain 色の画像を結んだ、仕上げのパスのセット。
    pub(in crate::renderer) fn 仕上げのセット(&self) -> &仕上げのセット {
        &self.仕上げのセット
    }

    /// @explain 3Dの絵を残しておく視点の、命令を積む工程へ渡す残しておく3Dの絵の画像の組と今の絵の有無。残しておかない視点では値を持たない。
    pub(in crate::renderer) fn 残しておく3dの絵の画像組(&self) -> Option<残しておく3Dの絵の画像組> {
        self.残しておく3dの絵.as_ref().map(残しておく3Dの絵::to画像組)
    }

    /// @explain その視点を描いたフレームが提示まで到達した後に、この描画での3Dの絵に応じて反映する。残しておく3Dの絵へ写した視点は、絵を持つ状態へ移す。
    /// 完全な描き方の中間画像と違い履歴を持たないため、ほかに反映するものは無い。残しておいた絵を複写した視点は何も変えない。
    pub(in crate::renderer) fn 提示したフレームを反映する(&mut self, 扱い: この描画での3Dの絵) {
        if let (この描画での3Dの絵::描き直す(残しておく絵への書き込み::書き込む), Some(絵)) = (扱い, self.残しておく3dの絵.as_mut()) {
            絵.on絵を書いたフレームを提示した();
        }
    }

    /// @explain 3Dの絵を残しておく視点の中間画像か。寸法を変えて作り直すときに、新しい中間画像にも残しておく3Dの絵を確保するかを決める。
    pub(in crate::renderer) fn 残し方(&self) -> 視点の3Dの絵の残し方 {
        self.残しておく3dの絵.as_ref().map_or(視点の3Dの絵の残し方::残さない, |_| 視点の3Dの絵の残し方::残しておく)
    }

    /// @explain @contract 仕上げのセット・色の画像・深度・残しておく3Dの絵の順に破棄する。仕上げのセットは色の画像を結んでいるため、色の画像より先に破棄する。
    pub(in crate::renderer) fn 破棄する(&self, device: &GPUデバイス) {
        self.仕上げのセット.破棄する(device);
        self.色の画像.破棄する(device);
        self.深度バッファ.破棄する(device);
        if let Some(絵) = &self.残しておく3dの絵 {
            絵.破棄する(device);
        }
    }
}
