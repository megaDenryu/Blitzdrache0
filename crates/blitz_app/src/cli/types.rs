//! @explain CLI引数から得る型: 起動モード・起動設定。既定値の組み立ては`default`にある。

mod default;
mod launch_mode;
#[path = "types/フレームの書き出しの指定.rs"]
mod フレームの書き出しの指定;
#[path = "types/フレームダンプの書き出し先def.rs"]
mod フレームダンプの書き出し先def;
#[path = "types/描画機会の数の引数.rs"]
mod 描画機会の数の引数;
#[path = "types/終わり方による合否def.rs"]
mod 終わり方による合否def;
#[path = "types/読み戻しの検証.rs"]
mod 読み戻しの検証;
pub(in crate::cli) use フレームの書き出しの指定::check走査の書き出し先;
pub(crate) use フレームダンプの書き出し先def::フレームダンプの書き出し先;
pub(in crate::cli) use 描画機会の数の引数::{try_parseスモーク実行の描画機会の数, try_parseベンチ実行の描画機会の数};
pub(crate) use 終わり方による合否def::終わり方による合否;
pub(crate) use 読み戻しの検証::読み戻し検収起動設定;
pub(crate) use {launch_mode::起動モード, フレームの書き出しの指定::フレームダンプ指定, フレームの書き出しの指定::書き出す画像};

use super::{ストリーミング起動設定, 布の作り方, 描画対象の並べ方, 遊ぶゲームの指定};
use super::{ホストの上書きの起動設定def::ホストの上書きの起動設定, 報告の起動設定def::報告の起動設定, 起動時シーンの起動設定def::起動時シーンの起動設定};
use crate::app::frame::描画の計測つまみ;

/// @explain @purpose @contract @coupled @see CLI引数から得た起動設定。
///
/// 各フィールドはCLI引数の群1つと既定値に対応する。使い手が同じ指定は、名前の付いた構造体(`報告`・`起動時シーン`・`ホストの上書き`)が持つ。
/// フィールド名で対応させて詳細を次に記す。
///
/// - `起動時シーン`: 起動時に読む世界と、そのアセットディレクトリ・シェーダーの入口・粒子表示。
/// - `描画対象の並べ方`: 起動時シーンの描画対象の並べ方。`--object-count`が複製する件数を、`--reverse-draw-order`が束の中の走査順を決める。
/// - `報告`: 終了時や実行中に出す報告の有無。
/// - `個体詳細段探査刻み`: `--lod-probe-step <メートル>`指定でSome。1フレームおきにカメラをZ方向へこの距離だけ動かして戻し、詳細段の境界をまたぐ往復を作る。
/// - `計測つまみ`: シーンの画素段が本番の色の代わりに出す診断(`--debug-cascade-bands`が距離区分の可視化を、`--debug-shadow-loss`が影可視度の診断を選ぶ。既定は出さない)と、影キャスター全体の有無(`--no-shadow-casters`で全て外す。既定は通常に描く。全て外すと地形も個体も布も距離区分のパスへ積まないため、シャドウパスに残る計算コストが深度配列の消去と保存だけになり、個体だけを外す指定との差が地形の描画計算コストになる)。
/// - `フレームダンプ先`: `--dump-frame <ベース名>`と`--dump-hdr-frame <ベース名>`指定で、最終フレーム(--frames必須)の読み戻しを書き出す。書き出す画像と外部形式と、同時指定を拒むことは指定の型が持つ。既定は指定なし。
/// - `露出`: `--exposure <倍率>`指定で変更。既定は1.0(明るさの圧縮前にHDR輝度へ掛ける露出倍率、判断39)。
/// - `ブレンド`: `--blend <0..1>`指定で変更。既定は0.0(アニメーションクリップ2本のブレンド係数、判断45)。
/// - `布の作り方`: 布シミュレーションの方式(判断52・56)。`--cloth`=吊るし布(全シーン可)、`--cloth-cape`=マント(fox限定、キャラ追従)、`--cloth-xpbd-reference <コンプライアンス>`=CPUの参照計算と突き合わせる吊るし布(Issue #36の確認)、`--cloth-xpbd-reference-below-floor <コンプライアンス>`=同じ突き合わせで、目標が床の下にある世界固定点を1本持つ布(Issue #37の是正)。参照比較の後ろに`--cloth-xpbd-reference-bending <曲げのコンプライアンス>`(既定10)と`--cloth-xpbd-reference-shape <vertical-top-row|horizontal-top-row|horizontal-two-edges|horizontal-one-point>`(既定vertical-top-row)を足せる(Issue #38)。既定はなし。
/// - `検証計画`: 起動指定が直に選ぶ検証計画。`--window-rebuild`と`--shader-reload`がそれぞれの選択肢を選び、どちらもピクセル判定を持たない(合否は検収側のxtaskが決める)。
/// - `ストリーミング`: チャンクストリーミングの有効化と容量上限。既定は無効(既存のスモークとベンチの挙動を変えない)。
/// - `遊ぶゲーム`: `--game`で選ぶ遊ぶゲーム。指定が無ければ「ゲームを遊ばない」であり、ゲーム更新が1つも走らない。
/// - `ホストの上書き`: ホストの上書きへ写る指定(ライティング・シャドウ計測・平行移動・選別・時刻と天空・局所可視性・時間再構成・ポスト処理・深度プリパス方式)。
/// - `開発用の画面を起動時に重ねるか`: 入口の関数が、起動引数を解析した直後に差し込まれた開発用の画面へ聞いて入れる。引数からは読まない。スモークの計画を選ぶ材料だけが読む。
pub(crate) struct 起動設定 {
    pub(crate) モード: 起動モード,
    pub(crate) 起動時シーン: 起動時シーンの起動設定,             // 起動時に読む世界とアセットディレクトリ
    pub(crate) 描画対象の並べ方: 描画対象の並べ方,               // --object-count / --reverse-draw-order が決める
    pub(crate) 報告: 報告の起動設定,                             // --report-* の有無
    pub(crate) 個体詳細段探査刻み: Option<blitz_math::メートル>, // --lod-probe-step <メートル>
    pub(crate) 計測つまみ: 描画の計測つまみ,                     // --debug-cascade-bands / --debug-shadow-loss / --no-shadow-casters
    pub(crate) フレームダンプ先: フレームダンプ指定,             // --dump-frame / --dump-hdr-frame。既定は指定なし
    pub(crate) 読み戻し検収: 読み戻し検収起動設定,
    pub(crate) 露出: blitz_appearance::露出倍率,              // --exposure <倍率>。既定1.0
    pub(crate) ブレンド: super::アニメーションのブレンド係数, // --blend <0..1>。既定0.0
    pub(crate) 布の作り方: 布の作り方,                        // --cloth / --cloth-cape / --cloth-xpbd-reference / --cloth-xpbd-reference-below-floor (+ -bending / -shape)。既定なし
    pub(crate) 検証計画: super::検証計画指定,                 // --window-rebuild / --shader-reload / --bundle-roundtrip / --scene-rect / --ui-only-alternation
    pub(crate) ストリーミング: ストリーミング起動設定,        // チャンクストリーミングの有効化と容量上限。既定は無効
    pub(crate) 遊ぶゲーム: 遊ぶゲームの指定,                  // --game。無指定はゲームを遊ばない
    pub(crate) ホストの上書き: ホストの上書きの起動設定,      // ホストの上書きへ写る指定の群
    pub(crate) 開発用の画面を起動時に重ねるか: bool,          // 入口の関数が開発用の画面の答えを入れる。既定false(何も重ねない開発用の画面の答え)
}

impl 起動設定 {
    /// @explain 開発用の画面を起動時に重ねるかの答えを入れた起動設定。入口の関数が、起動引数を解析した直後に、開発の道具が差し込まれた開発用の画面へ聞いた答えを入れる。
    #[must_use]
    pub(crate) fn with開発用の画面を起動時に重ねるか(mut self, 重ねるか: bool) -> Self {
        self.開発用の画面を起動時に重ねるか = 重ねるか;
        self
    }
}
