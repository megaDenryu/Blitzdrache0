//! エディターの起動の引数の語と標準出力の行の語の、読む側と渡す側の対応。触れるのは画面の自動テストとシーンビュー4つのGPU時間の計測と画面なしの起動を選ぶ引数の語と、画面なしの起動が出す配信のURLの行の前置きと、仕様編集の道具の種類の名前と拡張子と、物語編集の道具の種類の名前と拡張子と、Web の編集ファイルの自動保存を使う引数の語と、自動保存のファイルの拡張子と、Web の画面の置き場のフォルダの名前と、置き場のゲームのDLLの読み込みを走らせる引数の語と、その起動が終わるときの終了コード(成功と、ゲームのDLLの内容がビルドの記録と違って断ったとき)である。
//! Web の画面の置き場のフォルダの名前は、エディターが実行ファイルの隣から画面を読む名前と、`cargo xtask editor-browser` とインストーラーの組み立てがビルド結果を写す名前であり、片方だけを改めると、エディターが画面を見つけられず案内のページを返す。
//! エディターが起動の引数から読む語と、`cargo xtask editor-smoke`・`cargo xtask editor-four-views-gpu-time`・`cargo xtask editor-web-check`・`cargo xtask playtest-check` がエディターへ渡す語と、エディターが出す行を `cargo xtask editor-web-check` が読む前置きは、xtask がエディターのクレートへ依存しないために別々の宣言になる。
//! 片方だけを改めると、その起動をエディターが「知らない起動の引数」として拒み、検収が必ず落ちる。ここが機械的に見る。
//! 終了コードは、エディターが終わるときに返す値と、`cargo xtask playtest-check` がエディターの終わり方を判定するのに読む値である。片方だけを改めると、成功を失敗と読むか、断ったことを別の失敗と読む。
//! 終了コードの約束の残りの2つ(そのほかの失敗の1と、そのほかの照らし合わせで断ったときの3)は、xtask がコードを区別せず「そのほかの失敗」にまとめるため、写しを持たず、ここにも載せない。

use super::定数の組;

pub(super) const 定数一覧: [定数の組; 14] = [
    定数の組 {
        正本パス: "crates/blitz_editor/src/起動の指定def.rs",
        正本の前置き: "const 画面の自動テストの語: &str = ",
        写しパス: "xtask/src/エディターの画面の自動テスト.rs",
        写しの前置き: "const 画面の自動テストの引数: &str = ",
    },
    定数の組 {
        正本パス: "crates/blitz_editor/src/起動の指定def.rs",
        正本の前置き: "const シーンビュー4つのGPU時間の計測の語: &str = ",
        写しパス: "xtask/src/エディターのシーンビュー4つのgpu時間の計測.rs",
        写しの前置き: "const シーンビュー4つのGPU時間の計測の引数: &str = ",
    },
    定数の組 {
        正本パス: "crates/blitz_editor/src/エディターの起動の仕方def.rs",
        正本の前置き: "const 画面なしの語: &str = ",
        写しパス: "xtask/src/エディターのweb確認/起こしたエディターdef.rs",
        写しの前置き: "const 画面なしの引数: &str = ",
    },
    定数の組 {
        正本パス: "crates/blitz_editor/src/画面なしの起動def.rs",
        正本の前置き: "const 配信のURLの行の前置き: &str = ",
        写しパス: "xtask/src/エディターのweb確認/起こしたエディターdef.rs",
        写しの前置き: "const 配信のURLの行の前置き: &str = ",
    },
    定数の組 {
        正本パス: "crates/blitz_spec_editing_web/src/仕様編集の道具def.rs",
        正本の前置き: "const 仕様編集の道具の種類の語: &str = ",
        写しパス: "xtask/src/エディターのweb確認/仕様編集の筋書きdef.rs",
        写しの前置き: "pub(super) const 仕様編集の道具の種類の語: &str = ",
    },
    定数の組 {
        正本パス: "crates/blitz_spec_editing_core/src/保存の形def.rs",
        正本の前置き: "pub(crate) const 仕様データの点を除いた拡張子: &str = ",
        写しパス: "xtask/src/エディターのweb確認/仕様編集の筋書きdef.rs",
        写しの前置き: "pub(super) const 仕様編集の拡張子の語: &str = ",
    },
    定数の組 {
        正本パス: "crates/blitz_story_editing_web/src/物語編集の道具def.rs",
        正本の前置き: "const 物語編集の道具の種類の語: &str = ",
        写しパス: "xtask/src/エディターのweb確認/物語編集の筋書きdef.rs",
        写しの前置き: "pub(super) const 物語編集の道具の種類の語: &str = ",
    },
    定数の組 {
        正本パス: "crates/blitz_story_editing_core/src/物語帳def.rs",
        正本の前置き: "pub const 保存先の拡張子: ファイルの拡張子 = ファイルの拡張子::new(",
        写しパス: "xtask/src/エディターのweb確認/物語編集の筋書きdef.rs",
        写しの前置き: "pub(super) const 物語編集の拡張子の語: &str = ",
    },
    定数の組 {
        正本パス: "crates/blitz_editor/src/画面なしの起動def.rs",
        正本の前置き: "const 自動保存の語: &str = ",
        写しパス: "xtask/src/エディターのweb確認/起こし方def.rs",
        写しの前置き: "const 自動保存の引数: &str = ",
    },
    定数の組 {
        正本パス: "crates/blitz_editor_web_core/src/自動保存のファイルdef.rs",
        正本の前置き: "pub(crate) const 拡張子: ファイルの拡張子 = ファイルの拡張子::new(",
        写しパス: "xtask/src/エディターのweb確認/物語編集の復旧の筋書きdef.rs",
        写しの前置き: "const 自動保存の拡張子の語: &str = ",
    },
    定数の組 {
        正本パス: "crates/blitz_editor/src/イベントループの受け手def/実行ファイルの置き場のパスの宣言.rs",
        正本の前置き: "const WEBの画面の置き場の名前: &str = ",
        写しパス: "xtask/src/webの画面の写し.rs",
        写しの前置き: "pub(crate) const WEBの画面の置き場の名前: &str = ",
    },
    定数の組 {
        正本パス: "crates/blitz_editor/src/エディターの起動の仕方def.rs",
        正本の前置き: "const 試遊の読み込みの確認の語: &str = ",
        写しパス: "xtask/src/試遊の確認/エディターの読み込みの確認def.rs",
        写しの前置き: "const 試遊の読み込みの確認の引数: &str = ",
    },
    定数の組 {
        正本パス: "crates/blitz_editor/src/試遊の読み込みの確認.rs",
        正本の前置き: "const 成功の終了コード: u8 = ",
        写しパス: "xtask/src/試遊の確認/エディターの終了def.rs",
        写しの前置き: "const 成功の終了コード: i32 = ",
    },
    定数の組 {
        正本パス: "crates/blitz_editor/src/試遊の読み込みの確認.rs",
        正本の前置き: "const ゲームのDLLの内容の不一致で断った終了コード: u8 = ",
        写しパス: "xtask/src/試遊の確認/エディターの終了def.rs",
        写しの前置き: "const ゲームのDLLの内容の不一致で断った終了コード: i32 = ",
    },
];
