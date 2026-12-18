//! @contract @see Graphite のコードの行数の数え方が、規約の文のとおりであることを確かめる。
//! 参照: `.claude/規約/コード/分割.md` の「ファイル・関数の分割」(Graphiteのマクロの本体を数えから除くこと)

use crate::conform::graphiteのコード::Graphiteのマクロの本体の行;

fn 本体の行番号一覧(原文: &str) -> Vec<usize> {
    let 本体 = Graphiteのマクロの本体の行::原文から読む(原文);
    (1..=原文.lines().count()).filter(|行番号| 本体.含むか(*行番号)).collect()
}

struct 本体の行の見本 {
    名前: &'static str,
    原文: &'static str,
    期待する本体の行番号: &'static [usize],
}

#[test]
fn graphiteのマクロの本体の行だけを行数の数えから除きマクロの外の手書きのrustとgraphiteでないマクロの本体は除かない() {
    let 見本一覧 = [
        本体の行の見本 {
            名前: "schemaの宣言の本体だけを除き外の手書きの関数は除かない",
            原文: "use graphite;\n#[rustfmt::skip]\ngraphite::dynamic_graph_schema! {\n    schema 網 {\n        node 地点;\n    }\n}\nfn 手書き() {}\n",
            期待する本体の行番号: &[4, 5, 6],
        },
        本体の行の見本 {
            名前: "graphの中身と静的グラフの宣言の本体を除く",
            原文: "let g = graphite::graph!(網 {\n    甲 -> 乙;\n});\nstatic_graph_schema! {\n    x\n}\n",
            期待する本体の行番号: &[2, 5],
        },
        本体の行の見本 {
            名前: "graphiteでないマクロの本体や文字列とコメントの中の括弧は除かない",
            原文: "let 並び = vec![\n    1,\n];\nmy_graph! {\n    甲\n}\n// graph! {\nlet 文字列 = \"graph! {\";\nfn 何か() {\n}\n",
            期待する本体の行番号: &[],
        },
        本体の行の見本 {
            名前: "生成先の項を持つ最も内側のマクロの呼び出しをinstanceのマクロとして本体の行を除く",
            原文: "外側! {\n    fn 手書き() {}\n    組織! {\n        generated = \"generated/開発チーム.rs\";\n        graph 開発チーム;\n    }\n}\n",
            期待する本体の行番号: &[4, 5],
        },
    ];
    for 見本 in 見本一覧 {
        assert_eq!(本体の行番号一覧(見本.原文), 見本.期待する本体の行番号, "{}", 見本.名前);
    }
}
