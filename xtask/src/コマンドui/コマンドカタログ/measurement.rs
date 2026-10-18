//! 律速切り分け計測系コマンドの一覧。担当するのは、植生の密度・ストリーミング・XPBDの並列方式など
//! 特定の律速要因を条件別に切り分ける3件である。分けて持つのは、この系統の説明文が条件と軸の
//! 説明を伴って長くなり、全体計測の一覧の見通しを潰すためである。
//! 引数の定義は、条件の多い2件をコマンドごとの別ファイルが持ち、数1つで足りる1件は
//! このファイルが直接持つ。

#[path = "measurement/ow4_bench_arguments.rs"]
mod ow4_bench_arguments;
#[path = "measurement/xpbdソルバーの計測の引数.rs"]
mod xpbdソルバーの計測の引数;

use super::argument::引数定義;
use super::argument::省略したときの扱い::実装の既定に任せる;
use super::entry::コマンド項目;

const ストリーミング経路の資源計測の引数定義: &[引数定義] = &[引数定義::位置で渡す値を定義する("条件Aのフレーム数", "予算を十分に取った反復の条件Aで走らせるフレーム数", 実装の既定に任せる("3600"))];

pub(super) const 一覧: &[コマンド項目] = &[
    コマンド項目::from引数定義(
        "植生密度別の性能計測",
        "  ow4-bench [チャンクあたり個体数...] [--production-draw] [--time-of-day 秒] [シャドウ計測指定]  植生の密度だけを変えた25チャンク世界を各3回走らせ、CPU区間・GPU時間・計数・会計・プロセス実測を採る(既定は400・4000・40000体)。シャドウ計測指定は--shadow-resolution・--caster-margin・--max-shadow-distance・--shadow-caster-range・--camera-yaw・--camera-nudge・--no-instance-shadow・--no-shadow-casters・--no-instance-lod・--report-caster-distanceであり、そのままblitz_appへ渡る",
        ow4_bench_arguments::植生密度別の性能計測の引数定義,
    ),
    コマンド項目::from引数定義(
        "ストリーミング経路の資源計測",
        "  streaming-bench [フレーム数]  固定経路でチャンクを読み込みながら、予算を十分に取った反復のRAM・VRAM推移と、縮退させた読込・解除順の再現を測る",
        ストリーミング経路の資源計測の引数定義,
    ),
    コマンド項目::from引数定義(
        "XPBDの並列方式の計測",
        "  xpbd-solver-bench [--method atomic|coloring|two-stage|all] [--graph grid|irregular|both] [--iterations N] [--steps N] [--points N] [--compare-steps N]  XPBD共通拘束基盤の実装順2(Issue #35)。ラグランジュ乗数を拘束ごとに持つGPUの3つの並列方式(拘束ごとに1スレッドと固定小数の原子加算・グラフ彩色・二段階)を、規則格子(布と同じ構造とせん断)と接続数の不均一な不規則グラフの2種類で同じ条件で走らせ、一刻み(反復4回)のGPU時間をフレーム別の生値と窓の集約の両方で採る。グラフごとに方式をラテン方陣の回転(ABC・BCA・CAB)で3周し、1条件が1プロセス(ウィンドウを作らずGPUだけを使う)である。同じ入力で2回走らせたビット一致(sha256の指紋)・拘束違反の二乗平均平方根・短い実行でのCPUの正典式との差・バッファの合計バイト数・一刻みの計算の発行数・原子演算の有無・彩色の色の数と前計算の所要時間を条件ごとに並べる。採用の合否は判定せず(採用規則は実測を読んで設計正本へ書く)、機械判定は検証層の指摘0件・値がすべて有限・報告した分位が生標本から再現されること・3方式すべて(固定小数の整数の原子加算を含む)の2回の実行のビット一致・CPU参照との差が許容に収まることの5つである。生値はtarget/xpbd_solver_bench/raw.tsv、窓の集約と方式ごとの量はwindow.tsvへ残り、実行ごとの標準出力も同じディレクトリにある",
        xpbdソルバーの計測の引数::XPBDの並列方式の計測の引数定義,
    ),
];
