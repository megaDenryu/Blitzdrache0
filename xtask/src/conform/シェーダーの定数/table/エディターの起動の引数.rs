//! エディターの起動の引数の語の、読む側と渡す側の対応。触れるのは画面の自動テストと地形の焼き直しの計測とシーンビュー4つのGPU時間の計測を選ぶ引数の語と、計測の丘を4つのチャンクの角に置く語だけである。
//! エディターが起動の引数から読む語と、`cargo xtask editor-smoke`・`cargo xtask editor-terrain-rebake`・`cargo xtask editor-four-views-gpu-time` がエディターへ渡す語は、xtask がエディターのクレートへ依存しないために別々の宣言になる。
//! 片方だけを改めると、その起動をエディターが「知らない起動の引数」として拒み、検収が必ず落ちる。ここが機械的に見る。

use super::定数の組;

pub(super) const 定数一覧: [定数の組; 4] = [
    定数の組 {
        正本パス: "crates/blitz_editor/src/起動の指定def.rs",
        正本の前置き: "const 画面の自動テストの語: &str = ",
        写しパス: "xtask/src/エディターの画面の自動テスト.rs",
        写しの前置き: "const 画面の自動テストの引数: &str = ",
    },
    定数の組 {
        正本パス: "crates/blitz_editor/src/起動の指定def.rs",
        正本の前置き: "const 地形の焼き直しの計測の語: &str = ",
        写しパス: "xtask/src/エディターの地形の焼き直しの計測.rs",
        写しの前置き: "const 地形の焼き直しの計測の引数: &str = ",
    },
    定数の組 {
        正本パス: "crates/blitz_editor/src/起動の指定def.rs",
        正本の前置き: "const 四つのチャンクの角の語: &str = ",
        写しパス: "xtask/src/エディターの地形の焼き直しの計測.rs",
        写しの前置き: "const 四つのチャンクの角の引数: &str = ",
    },
    定数の組 {
        正本パス: "crates/blitz_editor/src/起動の指定def.rs",
        正本の前置き: "const シーンビュー4つのGPU時間の計測の語: &str = ",
        写しパス: "xtask/src/エディターのシーンビュー4つのgpu時間の計測.rs",
        写しの前置き: "const シーンビュー4つのGPU時間の計測の引数: &str = ",
    },
];
