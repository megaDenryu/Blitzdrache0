//! エディターの起動の引数の語と標準出力の行の語の、読む側と渡す側の対応。触れるのは画面の自動テストとシーンビュー4つのGPU時間の計測と画面なしの起動を選ぶ引数の語と、画面なしの起動が出す配信のURLの行の前置きと、確認用のメモの道具の種類の名前である。
//! エディターが起動の引数から読む語と、`cargo xtask editor-smoke`・`cargo xtask editor-four-views-gpu-time`・`cargo xtask editor-web-check` がエディターへ渡す語と、エディターが出す行を `cargo xtask editor-web-check` が読む前置きは、xtask がエディターのクレートへ依存しないために別々の宣言になる。
//! 片方だけを改めると、その起動をエディターが「知らない起動の引数」として拒み、検収が必ず落ちる。ここが機械的に見る。

use super::定数の組;

pub(super) const 定数一覧: [定数の組; 5] = [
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
        正本パス: "crates/blitz_editor_check_tools/src/確認用のメモdef.rs",
        正本の前置き: "const 確認用の道具の種類の語: &str = ",
        写しパス: "xtask/src/エディターのweb確認/確認の筋書きdef.rs",
        写しの前置き: "const 確認用の道具の種類の語: &str = ",
    },
];
