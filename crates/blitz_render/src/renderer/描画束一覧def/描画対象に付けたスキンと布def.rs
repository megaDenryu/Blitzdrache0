//! @explain @purpose @contract 描画対象へ付けたスキンと布のGPU資源と、それを作るときに使う材料(スキニングと布のシェーダー・シーンの色の形式)。
//!
//! 付ける材料をこの型が生成のときから持つのは、スキンと布を描画束の追加のときに作るためである。束を追加するのは
//! レンダラーを作り終えた後であり、そのときシェーダー束はもう残っていない。
//! 付けたスキンと布は、付けた描画束の解除で外れる。外したものは描画束の資源と同じ破棄待ちへ預け、GPUが使い終えてから破棄する。
//! 描画シーン素材から資源を作る局面は`描画シーン素材からの作成`にある。

#[path = "描画対象に付けたスキンと布def/スキンと布の資源def.rs"]
mod スキンと布の資源def;
#[path = "描画対象に付けたスキンと布def/スキン済み頂点の差し替え先def.rs"]
mod スキン済み頂点の差し替え先def;
#[path = "描画対象に付けたスキンと布def/付けたスキンdef.rs"]
mod 付けたスキンdef;
#[path = "描画対象に付けたスキンと布def/付けた布def.rs"]
mod 付けた布def;
#[path = "描画対象に付けたスキンと布def/描画シーン素材からの作成.rs"]
mod 描画シーン素材からの作成;

use ash::vk;

use crate::error::{レンダラーError, 布Error};
use crate::shader_bundle::シェーダー束;
use crate::vulkan;
use crate::vulkan::frame::{布シャドウ描画入力, 布描画の外部資源, 布描画入力};
use crate::vulkan::gpuデバイス::GPUデバイス;
use crate::vulkan::skinning::スキニングの資源;
use crate::vulkan::sync::{フレームスロット添字, 描画完了を待ち終えたスロット};
use crate::vulkan::カメラ相対の基準原点::カメラ相対の基準原点;
use crate::コンピュートシェーダーdef::コンピュートシェーダー;
use crate::フレーム描画入力def::布フレーム入力;
use crate::布シェーダーdef::布シェーダー;
use crate::描画束id::描画束ID;

pub(in crate::renderer) use スキンと布の資源def::スキンと布の資源;
pub(in crate::renderer) use スキン済み頂点の差し替え先def::スキン済み頂点の差し替え先;
use 付けたスキンdef::付けたスキン;
use 付けた布def::付けた布;
pub(in crate::renderer) use 描画シーン素材からの作成::付ける資源の材料;

// @explain @contract 描画対象へ付けたスキンと布と、付けるときに使う材料。どちらも付けていないあいだはGPU資源を1つも持たない。
pub(in crate::renderer) struct 描画対象に付けたスキンと布 {
    スキニングのシェーダー: コンピュートシェーダー,
    布のシェーダー: 布シェーダー,
    シーンカラー形式: vk::Format, // 布をシーンへ描くパイプラインの色の形式。生成のときに描画先の構成から決まる
    付けたもの: スキンと布の資源,
}

impl 描画対象に付けたスキンと布 {
    // @explain スキンも布も付けていない状態を作る。シェーダー束からはスキニングと布のシェーダーだけを写して持つ。
    pub(in crate::renderer) fn new(シェーダー: &シェーダー束, シーンカラー形式: vk::Format) -> Self {
        Self {
            スキニングのシェーダー: シェーダー.スキニング.clone(),
            布のシェーダー: シェーダー.布.clone(),
            シーンカラー形式,
            付けたもの: スキンと布の資源::default(),
        }
    }

    // @explain @contract 作ったスキンと布を付ける。前提: `try_描画シーン素材から作る`が、付いているものと重ならないことを確認している。
    pub(in crate::renderer) fn 付ける(&mut self, 作ったもの: スキンと布の資源) {
        self.付けたもの.合わせる(作ったもの);
    }

    // @explain @contract その描画束へ付けたスキンと布を外して返す。返したものは、呼び出し元が描画束の資源と同じ破棄待ちへ預ける。
    pub(in crate::renderer) fn 描画束の分を外す(&mut self, 描画束の番号: 描画束ID) -> スキンと布の資源 {
        self.付けたもの.take描画束の分(描画束の番号)
    }

    pub(in crate::renderer) fn スキン済み頂点の差し替え先(&self) -> Option<スキン済み頂点の差し替え先> {
        self.付けたもの.スキン().map(|付けた| スキン済み頂点の差し替え先 {
            対象: 付けた.対象(),
            バッファ: 付けた.スキニング().出力バッファ(),
        })
    }

    pub(in crate::renderer) fn スキニング(&self) -> Option<&スキニングの資源> {
        self.付けたもの.スキン().map(|付けた| 付けた.スキニング())
    }

    pub(in crate::renderer) fn 布(&self) -> Option<&vulkan::cloth::布の資源> {
        self.付けたもの.布().map(|付けた| 付けた.布())
    }

    // @explain @contract そのフレームのスキン行列を書き込む(判断44)。付けたスキンの有無とスキン行列の有無は常に一致し、不一致は型付きエラーにする。
    pub(in crate::renderer) fn try_スキン行列を書き込む(
        &self, device: &GPUデバイス, 描画完了を待ち終えたスロット: &描画完了を待ち終えたスロット, 行列一覧: Option<&[[f32; 16]]>
    ) -> Result<(), レンダラーError> {
        match (self.スキニング(), 行列一覧) {
            (Some(スキニング), Some(行列一覧)) => スキニング.try_行列を書き込む(device, 描画完了を待ち終えたスロット, 行列一覧),
            (None, None) => Ok(()),
            (Some(_), None) => Err(レンダラーError::スキン行列不一致("スキン付きシーンなのにスキン行列が未指定".to_string())),
            (None, Some(_)) => Err(レンダラーError::スキン行列不一致("スキン無しシーンにスキン行列が指定された".to_string())),
        }
    }

    // @explain @contract そのフレームの布フレーム入力(介入・カプセル定数)を書き込む(判断53・54)。付けた布の有無と布の入力の有無は常に一致し、不一致は型付きエラーにする。
    pub(in crate::renderer) fn try_布フレームを書き込む(
        &self, device: &GPUデバイス, 描画完了を待ち終えたスロット: &描画完了を待ち終えたスロット, 布入力: Option<&布フレーム入力>
    ) -> Result<(), レンダラーError> {
        match (self.布(), 布入力) {
            (Some(布), Some(布入力)) => 布.try_フレーム入力を書き込む(device, 描画完了を待ち終えたスロット, 布入力),
            (None, None) => Ok(()),
            (Some(_), None) => Err(布Error::入力不一致("布付きレンダラーなのに布入力が未指定".to_string()).into()),
            (None, Some(_)) => Err(布Error::入力不一致("布無しレンダラーに布入力が指定された".to_string()).into()),
        }
    }

    // @explain @purpose 布の1フレーム描画入力。布を付けていなければ`None`である。布が束縛する布専用シャドウは布一式の外にあるため、呼び出し元が集めて渡す。
    // シャドウ側もシーン側も描画対象からセットを借りないため、束が1つも無いフレームでも布は同じ位置に描かれる。
    pub(in crate::renderer) fn try_to布描画入力(
        &self,
        フレーム添字: フレームスロット添字,
        布入力: Option<&布フレーム入力>,
        基準原点: カメラ相対の基準原点,
        シャドウ: Option<布シャドウ描画入力>,
    ) -> Result<Option<布描画入力>, レンダラーError> {
        let Some(一式) = self.布() else {
            return Ok(None);
        };
        let 布入力 = 布入力.ok_or_else(|| 布Error::入力不一致("布付きレンダラーなのに布入力が未指定".to_string()))?;
        let シャドウ = シャドウ.ok_or_else(|| 布Error::入力不一致("布付きレンダラーなのに布専用シャドウ資源が無い".to_string()))?;
        Ok(Some(一式.to描画入力(フレーム添字, 布入力, 基準原点, 布描画の外部資源 { シャドウ })))
    }

    // @explain @contract その番号の描画束の描画対象へスキンを付けているか。スキンを付けた束は差し替えられない。
    pub(in crate::renderer) fn 描画束へスキンを付けているか(&self, 描画束の番号: 描画束ID) -> bool {
        self.付けたもの.スキン().is_some_and(|付けた| 付けた.対象().描画束の番号() == 描画束の番号)
    }

    // @contract 前提: GPUの全作業の完了を待ってから呼ぶ。まだ付けているスキンと布をすべて破棄する。
    pub(in crate::renderer) fn 破棄する(&mut self, device: &GPUデバイス) {
        std::mem::take(&mut self.付けたもの).破棄する(device);
    }
}
