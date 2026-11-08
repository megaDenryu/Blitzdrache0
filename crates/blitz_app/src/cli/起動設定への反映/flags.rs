//! 値を伴わない1つのフラグを起動設定へ反映する工程。受け取るのは起動設定と引数の語、返すものは無い。
//! 知らない語を黙って読み飛ばすのは、この工程が値を伴う引数の反映(親モジュール)で処理されなかった語だけを受け取るためである。

use super::super::局所可視性の設定::拡散間接方式の起動上書き;
use super::super::時間再構成の設定::時間再構成方式の起動上書き;
use super::super::{プレイヤー位置源, 布の作り方, 描画対象の走査順, 検証計画指定, 粒子表示モード, 起動設定};
use blitz_game_host::{入り切りの上書き, 除外の上書き};
use blitz_render::フレーム描画入力def::影のキャスター指定;

pub(super) fn apply引数値(設定: &mut 起動設定, 引数値: &str) {
    match 引数値 {
        "--unlit" => 設定.ホストの上書き.ライティング.入り切り = 入り切りの上書き::切る,
        "--particles" => 設定.起動時シーン.粒子表示 = 粒子表示モード::粒子トイ,
        "--report-gpu-times" => 設定.報告.gpu時間 = true,
        "--report-gpu-frame-times" => 設定.報告.gpu時間のフレーム別生値 = true,
        "--report-atmosphere-passes" => 設定.報告.大気のベイク済み画像パス数 = true,
        "--report-frame-times" => 設定.報告.フレーム時間 = true,
        "--report-display-timing" => 設定.報告.実表示時間 = true,
        "--report-memory" => 設定.報告.gpuメモリ = true,
        "--report-draw-issue" => 設定.報告.描画発行 = true,
        "--report-caster-distance" => 設定.報告.キャスター距離分布 = true,
        "--report-instance-sections" => 設定.報告.インスタンス区間 = true,
        "--reverse-draw-order" => 設定.描画対象の並べ方 = 設定.描画対象の並べ方.with走査順(描画対象の走査順::逆順),
        "--no-instance-cull" => 設定.ホストの上書き.選別.インスタンス可視判定 = 入り切りの上書き::切る,
        "--no-instance-lod" => 設定.ホストの上書き.選別.インスタンス段選択 = 入り切りの上書き::切る,
        "--no-instance-shadow" => 設定.ホストの上書き.選別.インスタンス影キャスター = 入り切りの上書き::切る,
        "--no-shadow-casters" => 設定.計測つまみ.影のキャスター = 影のキャスター指定::全て外す,
        "--no-distant-shadow" => 設定.ホストの上書き.選別.遠景影キャスター = 入り切りの上書き::切る,
        "--no-explicit-shadow-bands" => 設定.ホストの上書き.シャドウ計測.明示境界を使わない = true,
        "--no-ssao" => 設定.ホストの上書き.局所可視性.方式の上書き = 拡散間接方式の起動上書き::環境のみで描く,
        "--no-taa" => 設定.ホストの上書き.時間再構成 = 時間再構成方式の起動上書き::使わないで描く,
        "--report-motion-vector" => 設定.読み戻し検収.動きベクトルを報告するか = true,
        "--report-temporal-reconstruction" => 設定.読み戻し検収.時間再構成を報告するか = true,
        "--report-temporal-reconstruction-injection" => 設定.読み戻し検収.時間再構成の合成入力を突き合わせるか = true,
        "--report-cluster-assignment" => 設定.読み戻し検収.クラスタ選別の割り当てを報告するか = true,
        "--dump-preceding-frame" => 設定.読み戻し検収.先行フレームも書き出すか = true,
        "--dev-ui" => 設定.起動時シーン.開発ui初期有効 = true,
        "--debug-cascade-bands" => 設定.計測つまみ.画素診断 = blitz_render::cascade::画素診断::距離区分の可視化,
        "--debug-shadow-loss" => 設定.計測つまみ.画素診断 = blitz_render::cascade::画素診断::影可視度の診断,
        _ if super::super::時刻と天空のフラグ::apply引数値(&mut 設定.ホストの上書き.時刻と天空, 引数値) => {}
        "--no-post" => 設定.ホストの上書き.ポスト処理 = 除外の上書き::外す,
        "--cloth" => 設定.布の作り方 = 布の作り方::吊るし布,
        "--cloth-cape" => 設定.布の作り方 = 布の作り方::マント,
        "--window-rebuild" => 設定.検証計画 = 検証計画指定::ウィンドウ再構築,
        "--shader-reload" => 設定.検証計画 = 検証計画指定::シェーダー差し替え,
        "--bundle-roundtrip" => 設定.検証計画 = 検証計画指定::描画束の往復,
        "--scene-rect" => 設定.検証計画 = 検証計画指定::シーンの矩形,
        "--ui-only-alternation" => 設定.検証計画 = 検証計画指定::UIだけの描画との交互,
        "--parallel-full-view" => 設定.検証計画 = 検証計画指定::平行投影の完全な描き方の視点,
        "--two-windows" => 設定.検証計画 = 検証計画指定::二つのウインドウ,
        "--streaming" => 設定.ストリーミング.有効 = true,
        "--streaming-route" => 設定.ストリーミング.位置源 = プレイヤー位置源::固定経路,
        "--instance-stream-route" => 設定.ストリーミング.位置源 = プレイヤー位置源::インスタンスストリーム経路,
        "--report-streaming" => 設定.ストリーミング.報告する = true,
        "--report-streaming-summary" => 設定.ストリーミング.要約を報告する = true,
        _ => {}
    }
}
