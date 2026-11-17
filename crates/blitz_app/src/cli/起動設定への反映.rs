//! 値を伴う1つのCLI引数を起動設定へ反映する。値を伴わないフラグの反映は`flags`が持つ。

#[path = "起動設定への反映/flags.rs"]
mod flags;

use std::slice::Iter;

use super::types::{try_benchmark_frames引数を処理する, try_frames引数を処理する};
use super::{
    ストリーミングの値付きの引数, ストリーミングの指定の解析Error, パスの引数, 個体詳細段の引数, 参照比較の床の下の固定点, 地形詳細段の継ぎ目検査の引数, 局所光の件数の引数, 局所可視性の設定, 布の参照比較の引数, 影の引数,
    影を落とす灯の件数の引数, 描画の値付きの引数, 時刻の引数, 段差走査引数, 深度先行パス引数, 画面の画素の引数, 自動露出の探針の引数, 起動引数の解析Error, 起動時シーン, 起動設定, 遊ぶゲームの指定def, 遠方環境の検収条件の引数, 配置の引数,
};

pub(super) fn try_apply引数値(設定: &mut 起動設定, 引数値: &str, 残り: &mut Iter<String>) -> Result<(), 起動引数の解析Error> {
    match 引数値 {
        "--frames" => 設定.モード = try_frames引数を処理する(残り)?,
        "--benchmark-frames" => 設定.モード = try_benchmark_frames引数を処理する(残り)?,
        "--ibl-step-scan" | "--ibl-step-control" => 設定.モード = 段差走査引数::try_引数を処理する(残り, 引数値)?,
        パスの引数::シェーダー入口の選択肢 => 設定.起動時シーン.シェーダーの入口ファイル = パスの引数::try_シェーダー入口の指定の引数を処理する(残り)?,
        "--scene" => 設定.起動時シーン.シーン = 起動時シーン::try_from引数(残り)?,
        "--game" => 設定.遊ぶゲーム = 遊ぶゲームの指定def::try_遊ぶゲームの指定の引数を処理する(残り)?,
        パスの引数::アセットルートの選択肢 => 設定.起動時シーン.アセットディレクトリ = パスの引数::try_アセットルートの指定の引数を処理する(残り)?,
        "--object-count" => 設定.描画対象の並べ方 = 設定.描画対象の並べ方.with件数(描画の値付きの引数::try_object_count引数を処理する(残り)?),
        "--dump-frame" | "--dump-hdr-frame" | "--dump-depth-frame" => 設定.フレームダンプ先.try_apply値付き引数(残り, 引数値)?,
        "--report-sky-pixel" => 設定.読み戻し検収.空の代表画素 = 画面の画素の引数::try_report_sky_pixel引数を処理する(残り)?,
        "--auto-exposure-probe" => 設定.読み戻し検収.自動露出の探り色 = Some(自動露出の探針の引数::try_引数を処理する(残り)?),
        "--report-auto-exposure" => 設定.読み戻し検収.自動露出を報告するか = true,
        "--indirect-probe" => 設定.読み戻し検収.遠方環境の検収条件 = Some(遠方環境の検収条件の引数::try_引数を処理する(残り)?),
        "--exposure" => 設定.露出 = 描画の値付きの引数::try_exposure引数を処理する(残り)?,
        "--cloth-xpbd-reference" => 設定.布の作り方 = 布の参照比較の引数::try_布のxpbd参照比較の引数を処理する(残り, 引数値, 参照比較の床の下の固定点::持たない)?,
        "--cloth-xpbd-reference-below-floor" => 設定.布の作り方 = 布の参照比較の引数::try_布のxpbd参照比較の引数を処理する(残り, 引数値, 参照比較の床の下の固定点::持つ)?,
        "--cloth-xpbd-reference-bending" => 設定.布の作り方 = 布の参照比較の引数::try_布の曲げのコンプライアンスの引数を処理する(残り, 設定.布の作り方)?,
        "--cloth-xpbd-reference-shape" => 設定.布の作り方 = 布の参照比較の引数::try_参照比較の題材の形の引数を処理する(残り, 設定.布の作り方)?,
        "--global-offset" => 設定.ホストの上書き.平行移動.大域ずらし量 = 配置の引数::try_大域ずらし量の引数を処理する(残り)?,
        "--camera-nudge" => 設定.ホストの上書き.平行移動.カメラずれ = 配置の引数::try_カメラずれの引数を処理する(残り)?,
        "--camera-pitch" => 設定.ホストの上書き.平行移動.カメラ俯角差分 = 配置の引数::try_カメラ俯角の引数を処理する(残り)?,
        "--camera-yaw" => 設定.ホストの上書き.平行移動.カメラ方位差分 = 配置の引数::try_カメラ方位の引数を処理する(残り)?,
        "--shadow-resolution" => 設定.ホストの上書き.シャドウ計測.一辺解像度 = Some(影の引数::try_shadow_resolution引数を処理する(残り)?),
        "--caster-margin" => 設定.ホストの上書き.シャドウ計測.キャスター余白 = Some(影の引数::try_caster_margin引数を処理する(残り)?),
        "--max-shadow-distance" => 設定.ホストの上書き.シャドウ計測.最大影距離 = Some(影の引数::try_max_shadow_distance引数を処理する(残り)?),
        "--shadow-caster-range" => 設定.ホストの上書き.シャドウ計測.影の視距離 = Some(影の引数::try_shadow_caster_range引数を処理する(残り)?),
        "--time-of-day" => 設定.ホストの上書き.時刻と天空.一日内時刻の秒 = Some(時刻の引数::try_time_of_day引数を処理する(残り)?),
        "--time-scale" => 設定.ホストの上書き.時刻と天空.時間倍率 = Some(時刻の引数::try_time_scale引数を処理する(残り)?),
        "--lod-crack-pair" => 設定.ストリーミング.詳細段継ぎ目検査 = Some(地形詳細段の継ぎ目検査の引数::try_引数を処理する(残り)?),
        "--lod-crack-missing" => {
            let 欠落座標 = 地形詳細段の継ぎ目検査の引数::try_欠落引数を処理する(残り)?;
            let Some(検査) = &mut 設定.ストリーミング.詳細段継ぎ目検査 else {
                return Err(ストリーミングの指定の解析Error::詳細段継ぎ目検査不正("--lod-crack-pairより先に欠落指定がある".to_string()).into());
            };
            検査.欠落座標 = Some(欠落座標);
        }
        "--local-light-count" => 設定.ホストの上書き.ライティング.局所光の件数 = 局所光の件数の引数::try_引数を処理する(残り)?,
        "--point-light-shadow-count" => 設定.ホストの上書き.ライティング.影を落とす灯の件数 = 影を落とす灯の件数の引数::try_引数を処理する(残り)?,
        "--blend" => 設定.ブレンド = 描画の値付きの引数::try_blend引数を処理する(残り)?,
        "--lod-probe-step" => 設定.個体詳細段探査刻み = Some(個体詳細段の引数::try_個体別lod探査刻みの引数を処理する(残り)?),
        "--streaming-ram-limit" => {
            設定.ストリーミング.上限.ramバイト数 = ストリーミングの値付きの引数::try_ストリーミング上限引数を処理する(残り, 引数値)?;
        }
        "--streaming-vram-limit" => {
            設定.ストリーミング.上限.vramバイト数 = ストリーミングの値付きの引数::try_ストリーミング上限引数を処理する(残り, 引数値)?;
        }
        "--streaming-preload-radius" => {
            設定.ストリーミング.先読み半径 = ストリーミングの値付きの引数::try_先読み半径引数を処理する(残り)?;
        }
        "--streaming-route-start-east-meters" | "--streaming-route-start-south-meters" | "--streaming-route-end-east-meters" | "--streaming-route-end-south-meters" | "--streaming-route-meters-per-frame" => {
            ストリーミングの値付きの引数::try_apply固定経路引数(&mut 設定.ストリーミング.固定経路, 残り, 引数値)?;
        }
        "--streaming-loader-workers" | "--streaming-request-capacity" | "--streaming-completion-capacity" => {
            設定.ストリーミング.読込 = ストリーミングの値付きの引数::try_apply読込引数(設定.ストリーミング.読込, 残り, 引数値)?;
        }
        "--depth-prepass" => 設定.ホストの上書き.深度プリパス方式 = Some(深度先行パス引数::try_引数を処理する(残り)?),
        "--local-visibility-shape" => 設定.読み戻し検収.局所可視性の検収の形 = Some(局所可視性の設定::try_形の引数を処理する(残り)?),
        "--local-visibility-fixed" => 設定.ホストの上書き.局所可視性.可視度の固定 = 局所可視性の設定::try_固定の引数を処理する(残り)?,
        _ => flags::apply引数値(設定, 引数値),
    }
    Ok(())
}
