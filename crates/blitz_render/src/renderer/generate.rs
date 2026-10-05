//! レンダラーの生成手順。インスタンス〜スワップチェーンは`core_setup`、残りの資源は`generate_resources`へ委ねる。

mod assemble;
mod core_setup;
mod frame_resources;
mod generate_resources;
#[cfg(test)]
mod generate_tests;
use super::{ウインドウのハンドルの元, レンダラー};
use crate::auto_exposure::自動露出の設定;
use crate::cascade::影の一辺解像度;
use crate::cloth_material::布素材;
use crate::error::{レンダラーエラー, 生成要求不一致エラー};
use crate::extent::ウィンドウ寸法;
use crate::frame_composition::{フレームの処理位置, フレーム構成};
use crate::indirect_lighting::照明問い合わせ契約;
use crate::local_visibility::局所可視性の描画設定;
use crate::particle_material::粒子素材;
use crate::present_display::実表示計測要求;
use crate::render_scene_material::描画シーン素材;
use crate::shader_bundle::シェーダー束;
use crate::skin_mesh::スキンメッシュ素材;
use crate::temporal_reconstruction::時間再構成の描画設定;
use std::sync::Arc;

impl レンダラー {
    /// Vulkanインスタンスからスワップチェーン・各バッファ・各パイプライン・開発用UI(判断33)・ポストプロセス(判断38)・スキニング(判断44)・布(判断54)までを構築する。
    /// `ハンドルの元`はレンダラーが所有し、ウインドウに結び付く描画面を破棄した後に手放す。そのため呼び出し側は、ウインドウをレンダラーより長く持つ順を守らなくてよい。
    /// 前提: `ハンドルの元`は、値が生きているあいだネイティブのウインドウも生きている値である(今はWindowsの`winit::window::Window`だけを想定する。参照: `ウインドウのハンドルの元`)。
    /// 注意: 生成の途中で失敗したときも、作った描画面を破棄してからハンドルの元を手放す。論理デバイスから作りかけた資源は片付ける手段が無いため残す。
    #[allow(clippy::too_many_arguments)]
    pub fn 生成する(
        ハンドルの元: Arc<dyn ウインドウのハンドルの元>,
        寸法: ウィンドウ寸法,
        シェーダー: シェーダー束,
        描画シーン: 描画シーン素材,
        スキン: Option<スキンメッシュ素材>,
        布: Option<布素材>,
        粒子: Option<粒子素材>,
        フレーム構成: フレーム構成,
        実表示計測要求: 実表示計測要求,
        影の一辺: 影の一辺解像度,
        照明問い合わせ契約: 照明問い合わせ契約,
        自動露出の設定: 自動露出の設定,
        局所可視性の描画設定: 局所可視性の描画設定,
        時間再構成の描画設定: 時間再構成の描画設定,
    ) -> Result<Self, レンダラーエラー> {
        構成と素材を検査する(&フレーム構成, スキン.is_some(), 布.is_some(), 粒子.is_some())?;
        let コア = core_setup::コア資源を組み立てる(ハンドルの元, 寸法, 実表示計測要求)?;
        let 資源の生成結果 = generate_resources::組み立てる(generate_resources::生成要求 {
            環境: &コア.環境,
            提示: &コア.提示,
            シェーダー: &シェーダー,
            描画シーン: &描画シーン,
            スキン: スキン.as_ref(),
            布: 布.as_ref(),
            粒子素材: 粒子.as_ref(),
            フレーム構成,
            照明問い合わせ契約,
            自動露出の設定,
            局所可視性の描画設定,
            時間再構成の描画設定,
            影の一辺,
            タイムスタンプ対応か: コア.タイムスタンプ対応か,
            タイムスタンプ周期ns: コア.タイムスタンプ周期ns,
        });
        let 資源 = match 資源の生成結果 {
            Ok(値) => 値,
            Err(誤り) => {
                コア.後続の生成の失敗の後に描画面を破棄する();
                return Err(誤り);
            }
        };
        Ok(assemble::レンダラーを組み立てる(コア, 資源, フレーム構成))
    }
}

fn 構成と素材を検査する(構成: &フレーム構成, スキンあり: bool, 布あり: bool, 粒子あり: bool) -> Result<(), レンダラーエラー> {
    let 対応 = [(スキンあり, フレームの処理位置::スキニング), (布あり, フレームの処理位置::布シミュレーション), (粒子あり, フレームの処理位置::粒子)];
    for (素材あり, 処理位置) in 対応 {
        if 素材あり && !構成.含むか(処理位置) {
            return Err(生成要求不一致エラー::フレーム構成素材不一致(処理位置).into());
        }
    }
    Ok(())
}
