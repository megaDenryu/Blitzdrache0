//! resumed時の構築が受け取る材料と、返す一式の名前つきの形。担当するのは、17個の引数として並んでいた値を
//! 「何を読むか」と「どう描くか」の2つのまとまりへ分け、返す値へ名前を与えることだけである。
//!
//! 位置で並べた引数とタプルの戻り値をやめるのは、どちらも取り違えを型が止められないためである。引数側は同じ
//! `bool`が3つ並び、戻り値側は`Option`が2つ並んでいて、順序を入れ替えてもコンパイルが通っていた。

use crate::動いている世界::{アニメーション再生, 布の参照比較, 布プリセット};
use crate::cli::{布の作り方, 描画対象の並べ方, 粒子表示モード, 起動時シーン};
use crate::実行時アセット置き場def::実行時アセット置き場;
use crate::画面へ重ねるui::画面へ重ねるUI;
use blitz_display::アプリのウインドウdef::アプリのウインドウ;
use blitz_scene_conversion::{可視材料とプリミティブ描画項目の登録, 地表の層ごとのタイル素材, 束の描画入力};

// 起動時に読む世界の材料。どの生成物をどこから読み、どんな並びで描画対象を作るかを決める。
pub(in crate::app) struct 読み込む世界の材料<'材料> {
    pub(in crate::app) シーン: &'材料 起動時シーン,
    pub(in crate::app) アセット置き場: &'材料 実行時アセット置き場,
    pub(in crate::app) 描画対象の並べ方: 描画対象の並べ方,
    pub(in crate::app) 大域平行移動: blitz_math::大域ワールド位置, // --global-offsetが世界全体へ加える平行移動。描画の基準原点へ最後に合成する
    pub(in crate::app) チャンク一辺: Option<blitz_engine::チャンク一辺>,
    pub(in crate::app) 布の作り方: 布の作り方,
    pub(in crate::app) 基本刻み: blitz_math::秒, // 時間の規律の正本から注入した固定刻み1本の長さ。布の刻み幅はこの値から作る
}

// 起動時に決まり、以降は変わらない画面の作り方。見え方から決まる値の1つの組と、ゲームの起動指定と計測の要求が決めた値を持つ。
pub(in crate::app) struct 画面の作り方 {
    pub(in crate::app) レンダラーの生成条件: blitz_render::レンダラーの生成条件, // 天空の見え方と見え方の方式の組が決めた7つ
    pub(in crate::app) 粒子表示: 粒子表示モード,
    pub(in crate::app) 開発ui初期有効: bool,
    pub(in crate::app) 実表示計測要求: blitz_render::実表示計測要求,
}

// resumedで組み上げた一式。呼び出し元がアプリのフィールドへそのまま移す。
//
// アプリのウインドウのレンダラーはウィンドウの複製を自分で所有し、描画面を破棄した後に手放すため、この型のフィールドの並びは破棄の順に意味を持たない。
pub(in crate::app) struct 起動時に組み上げたウインドウと描画の材料 {
    pub(in crate::app) 表示: アプリのウインドウ,
    pub(in crate::app) 画面へ重ねるui: 画面へ重ねるUI,
    pub(in crate::app) アニメーション: Option<アニメーション再生>,
    pub(in crate::app) 布プリセット: Option<布プリセット>,
    pub(in crate::app) 布の参照比較: Option<布の参照比較>, // XPBDの参照比較の方式だけが持つ
    pub(in crate::app) 登録内容: 可視材料とプリミティブ描画項目の登録,
    pub(in crate::app) 遠景: Option<(blitz_engine::シーンデータ, 束の描画入力)>,
    pub(in crate::app) 地表の層のタイル: 地表の層ごとのタイル素材, // カタログを読んで初めて決まる層ごとのタイル。呼び出し元がアプリのフィールドへそのまま移す
    pub(in crate::app) カタログ: blitz_engine::カタログ,          // 起動時の世界を読んだカタログ。呼び出し元が動いている世界の資源の配線へ預ける
}
