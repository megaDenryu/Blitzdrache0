//! 検証・規約系コマンドの一覧。担当するのは検証列・規約検査・Graphiteの生成物の照合・生成した型の照合・型計測・起動スモーク確認・
//! 描画の出力の照合・設計の命題の検証・ビルドの中間データの掃除・対話メニュー・文書だけの規約検査・足場テストの検査・ブラウザ側の取り揃え・本番の漏れの検査の14件であり、開発者がツールへ最初に触れる入口をまとめて持つ。
//! 引数を解釈するのは検証の標準列と描画の出力の照合とビルドの中間データの掃除の3件であり、その定義もこのファイルが持つ。

use super::argument::省略したときの扱い::受け付けずに聞き直す;
use super::argument::{引数定義, 選択肢};
use super::entry::コマンド項目;
use crate::verify::{マージの前を指定する引数, 消さずに一覧だけ出す旗};
use crate::描画の出力の照合::{基準の表を書き出す動作, 照合の動作};

const 描画の出力の照合の動作の選択肢一覧: &[選択肢] = &[
    選択肢::new(基準の表を書き出す動作, "入口ごとに2回走らせ、一致した出力を基準の表へ書く"),
    選択肢::new(照合の動作, "入口ごとに1回走らせ、基準の表と照合する"),
];

const 描画の出力の照合の引数定義: &[引数定義] = &[
    引数定義::文字列から1つ選ぶ値を定義する(None, "動作", "基準の表を書くか、基準の表と照合するかを選ぶ", 受け付けずに聞き直す, 描画の出力の照合の動作の選択肢一覧),
    引数定義::位置で渡す値を定義する("ラベル", "recordでは書く基準の表の名前、compareでは照合する相手の表の名前。ASCIIの英数字と下線と横線だけを使える", 受け付けずに聞き直す),
];

pub(super) const 一覧: &[コマンド項目] = &[
    コマンド項目::from引数定義(
        "検証の標準列",
        "  verify [--before-merge]  検証の標準列 (conform -> release-leak-check -> design-verify -> graphite-check -> contract-check -> browser-supply -> browser-type-check -> browser-lint -> fmt --check -> check -> clippy -D warnings -A dead_code -> test) を実行する。--before-merge を付けると、conform の次に scaffold-check の段が入り、clippy が dead_code も数える (-D warnings)。マージの前の最後の検証で付ける。clippy は試遊の機能 (blitz_editor/試遊) も付けて、機能の下のコードも見る",
        &[引数定義::有無だけの旗を定義する(
            マージの前を指定する引数,
            "マージの前の最後の検証として回す。足場テストの消し忘れを調べる段を足し、clippy で dead_code も数える",
        )],
    ),
    コマンド項目::new(
        "規約適合の機械検査",
        "  conform          規約適合の機械検査 (100行制限/禁止文字列/不正allow/依存白リスト/参照パス実在/節参照実在/vulkan配下のDrop実装禁止)",
    ),
    コマンド項目::new(
        "文書だけの規約検査",
        "  conform-docs     文書だけを直したときに効く検査 (_doc/ と README.md の節参照の実在) だけを走らせる。ソースの規約は見ないため、ソースを直したときは conform を走らせる",
    ),
    コマンド項目::new(
        "足場テストの検査",
        "  scaffold-check   回帰テストの置き場 (src/テストツール/) の外にあるテストの関数 (#[test]・#[tokio::test]) を全部列挙し、1つでもあれば非0で終わる。足場テストの消し忘れ (ファイル名が足場tests) は分けて示す。verify --before-merge の段として走る",
    ),
    コマンド項目::new(
        "Graphiteの生成物の照合",
        "  graphite-check   Graphiteに依存するパッケージごとに cargo graphite generate --check を実行し、生成物が宣言から生成し直した結果と一致することを確かめる (生成物を持つパッケージが対象から漏れたときと、生成器が Cargo.lock の固定の版から入れられていないときは、Cargo.lock の版を含む入れ直しのコマンドを表示して失敗する)",
    ),
    コマンド項目::new(
        "生成した型の照合",
        "  contract-check   型を生成するクレート(blitz_editor_web_core・blitz_story_editing_web・blitz_spec_editing_web)ごとに、contract-export と同じ実行ファイルの出力と editor_browser/src/生成 の下のファイルを比べ、違うか無いファイルがあれば全部並べ、cargo xtask contract-export で生成し直すよう案内して失敗する (editor_server の契約ファイルは見ない)",
    ),
    コマンド項目::new(
        "本番の漏れの検査",
        "  release-leak-check  本番のビルド (配布するゲームの blitz_app と、配るエディターの blitz_editor) の依存の解決 (cargo tree の通常の依存) に、共有DLL・ゲームのDLL・DLLの読み込み器・ビルドの記録のクレートが入っていないことを、組まずに確かめる (配布するゲームではさらにエディターのクレートも禁じる)。本番のビルドを組むコマンド (installer と計測用のリリースのビルド) も、組む前に同じ検査を行う。verify の段として conform の後に走る",
    ),
    コマンド項目::new(
        "ブラウザ側の取り揃え",
        "  browser-supply   editor_browser のビルドと検証が要る材料を、揃っていなければ揃える (サブモジュール SengenUI の git submodule update --init と、node_modules の導入の記録が package-lock.json より古いか無いときの npm ci)。揃っていれば何もしない。verify の段として走る",
    ),
    コマンド項目::new(
        "設計の命題の検証",
        "  design-verify    設計関係グラフを抽出し構造の法則の命題を検証して、証明済み・反証済み・未決定の件数を表示する (反証済み・未決定・命題が問う答えを弱める設計関係の抽出漏れのどれかが在れば非0で終わる)",
    ),
    コマンド項目::new(
        "型ごとの分量の計測",
        "  type-metrics     型ごとの宣言の件数(構造体はフィールド数、列挙は選択肢数)・impl分散ファイル数・メソッド数を多い順に表示する (違反判定はしない)",
    ),
    コマンド項目::new("起動スモーク確認", "  smoke            blitz_appを--framesで自動実行し、検証層の指摘件数0を終了コードで確認する"),
    コマンド項目::from引数定義(
        "描画の出力の照合",
        "  render-digest <record|compare> <ラベル>  描画の結果を確かめる検収の入口11本(terrain-visual・temporal-visual・sky-time・sky-lut・ibl-step・auto-exposure・temporal-reconstruction・motion-vector・indirect-probe・origin-invariance・smoke)を走らせる。recordは入口ごとに2回走らせ、2回で一致した出力のファイルの内容ハッシュと[xtask]の報告の項目(焼き上げのパスの本数を含む)をラベルの名前の基準の表へ書く(一致した出力が無い入口と失敗した入口があれば書かずに終了コード1)。compareは入口ごとに1回走らせて基準の表と照合し、照合した件数と一致した件数を表示し、基準に無い入口・失敗した入口・欠けた出力・中身の違う出力を全件並べて終了コード1にする。変更の前のコミットでrecordし、変更の後でcompareする。見ないもの: PNG・生成台帳・生の画素と数値の表の拡張子でないファイル・2回の記録で食い違った出力・記録の後に新しく現れた出力・GPUの時間・画面の目視",
        描画の出力の照合の引数定義,
    ),
    コマンド項目::from引数定義(
        "ビルドの中間データの掃除",
        "  clean-build-cache [--dry-run]  差分ビルドの中間データ・codexレビュー用のビルドの出力先・作業ツリーごとのビルドの出力先を、実在するものだけ消し、消した対象と解放した容量を1行ずつ表示する (--dry-runで消さずに一覧だけ出す。いま使っている出力先は消さない)",
        &[引数定義::有無だけの旗を定義する(消さずに一覧だけ出す旗, "消さずに、消せる対象と解放できる容量の一覧だけを出す")],
    ),
    コマンド項目::new("対話メニューの起動", "  menu             全コマンドを番号または矢印キーで選び、その場で実行する対話メニューを開く"),
];
