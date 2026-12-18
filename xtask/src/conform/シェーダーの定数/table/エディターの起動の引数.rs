//! @coupled @purpose エディターの起動の引数の語と標準出力の行の語の、読む側と渡す側の対応。触れるのは画面の自動テストとシーンビュー4つのGPU時間の計測と画面なしの起動を選ぶ引数の語と、画面なしの起動が出す配信のURLの行の前置きと、仕様編集の道具の種類の名前と拡張子と、物語編集の道具の種類の名前と拡張子と、Web の編集ファイルの自動保存を使う引数の語と、自動保存のファイルの拡張子と、Web の画面フォルダーの名前である。
//! Web の画面フォルダーの名前は、エディターが実行ファイルの隣から画面を読む名前と、`cargo xtask editor-browser` とインストーラーの組み立てがビルド結果を写す名前であり、片方だけを改めると、エディターが画面を見つけられず案内のページを返す。
//! エディターと開発用の実行ファイルが起動の引数から読む語と、`cargo xtask editor-smoke`・`cargo xtask editor-four-views-gpu-time`・`cargo xtask editor-web-check` がそれらへ渡す語と、エディターが出す行を `cargo xtask editor-web-check` が読む前置きは、xtask がそれらのクレートへ依存しないために別々の宣言になる。画面の自動テストの語とシーンビュー4つのGPU時間の計測の語は、開発用の実行ファイル `crates/blitz_editor_dev` が持つ。
//! 片方だけを改めると、その起動を受け手が「知らない起動の引数」として拒み、検収が必ず落ちる。ここが機械的に見る。

use super::定数の組;

pub(super) const 定数一覧: [定数の組; 11] = [
    定数の組 {
        正本パス: "crates/blitz_editor_dev/src/起動の指定def.rs",
        正本の前置き: "const 画面の自動テストの語: &str = ",
        コピーのパス: "xtask/src/エディターの画面の自動テスト.rs",
        コピーの前置き: "const 画面の自動テストの引数: &str = ",
    },
    定数の組 {
        正本パス: "crates/blitz_editor_dev/src/起動の指定def.rs",
        正本の前置き: "const シーンビュー4つのGPU時間の計測の語: &str = ",
        コピーのパス: "xtask/src/エディターのシーンビュー4つのgpu時間の計測.rs",
        コピーの前置き: "const シーンビュー4つのGPU時間の計測の引数: &str = ",
    },
    定数の組 {
        正本パス: "crates/blitz_editor/src/エディターの起動の仕方def.rs",
        正本の前置き: "const 画面なしの語: &str = ",
        コピーのパス: "xtask/src/エディターのweb確認/起動したエディターdef.rs",
        コピーの前置き: "const 画面なしの引数: &str = ",
    },
    定数の組 {
        正本パス: "crates/blitz_editor/src/画面なしの起動def.rs",
        正本の前置き: "const 配信のURLの行の前置き: &str = ",
        コピーのパス: "xtask/src/エディターのweb確認/起動したエディターdef.rs",
        コピーの前置き: "const 配信のURLの行の前置き: &str = ",
    },
    定数の組 {
        正本パス: "crates/blitz_spec_editing_web/src/仕様編集の道具def.rs",
        正本の前置き: "const 仕様編集の道具の種類の語: &str = ",
        コピーのパス: "xtask/src/エディターのweb確認/仕様編集の筋書きdef.rs",
        コピーの前置き: "pub(super) const 仕様編集の道具の種類の語: &str = ",
    },
    定数の組 {
        正本パス: "crates/blitz_spec_editing_core/src/保存の形def.rs",
        正本の前置き: "pub(crate) const 仕様データの点を除いた拡張子: &str = ",
        コピーのパス: "xtask/src/エディターのweb確認/仕様編集の筋書きdef.rs",
        コピーの前置き: "pub(super) const 仕様編集の拡張子の語: &str = ",
    },
    定数の組 {
        正本パス: "crates/blitz_story_editing_web/src/物語編集の道具def.rs",
        正本の前置き: "const 物語編集の道具の種類の語: &str = ",
        コピーのパス: "xtask/src/エディターのweb確認/物語編集の筋書きdef.rs",
        コピーの前置き: "pub(super) const 物語編集の道具の種類の語: &str = ",
    },
    定数の組 {
        正本パス: "crates/blitz_story_editing_core/src/物語帳def.rs",
        正本の前置き: "pub const 保存先の拡張子: ファイルの拡張子 = ファイルの拡張子::new(",
        コピーのパス: "xtask/src/エディターのweb確認/物語編集の筋書きdef.rs",
        コピーの前置き: "pub(super) const 物語編集の拡張子の語: &str = ",
    },
    定数の組 {
        正本パス: "crates/blitz_editor/src/画面なしの起動def.rs",
        正本の前置き: "const 自動保存の語: &str = ",
        コピーのパス: "xtask/src/エディターのweb確認/起こし方def.rs",
        コピーの前置き: "const 自動保存の引数: &str = ",
    },
    定数の組 {
        正本パス: "crates/blitz_editor_core/src/自動保存のファイルdef.rs",
        正本の前置き: "pub(crate) const 拡張子: ファイルの拡張子 = ファイルの拡張子::new(",
        コピーのパス: "xtask/src/エディターのweb確認/物語編集の復旧の筋書きdef.rs",
        コピーの前置き: "const 自動保存の拡張子の語: &str = ",
    },
    定数の組 {
        正本パス: "crates/blitz_editor/src/実行ファイルのフォルダーのパスの宣言.rs",
        正本の前置き: "const WEBの画面のフォルダーの名前: &str = ",
        コピーのパス: "xtask/src/webの画面のコピー.rs",
        コピーの前置き: "pub(crate) const WEBの画面のフォルダーの名前: &str = ",
    },
];
