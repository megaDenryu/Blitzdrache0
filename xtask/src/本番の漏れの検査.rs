//! 本番の漏れの検査: 本番のビルド(配布するゲームのビルドと、配るエディターのビルド)に、開発中のビルドだけが使うDLLのクレート・標準ライブラリのDLLへの依存・(配布するゲームには)エディターのクレートが入っていないことを、機械で確かめる。
//! `cargo xtask release-leak-check` の実体であり、2つの層で止める。
//!
//! - 組む前の依存の解決の検査: 本番のビルドを組むコマンドと同じパッケージの選択と機能の指定で `cargo tree` に依存の解決を求め、禁じるクレートが無いことを確かめる。組まないため短く終わり、`cargo xtask verify` の段として毎回走る。
//! - 組んだ後の取り込みの表の検査: 組んだ実行ファイルの通常の取り込みの表と遅延の取り込みの表に、標準ライブラリのDLLと共有DLLとゲームのDLLが無いことを確かめる。依存が正しくても、組む環境の指定で標準ライブラリがDLLになった場合を捕まえる、ただ1つの層である。
//!
//! 本番のビルドを組むコマンド(計測用のリリースのビルドと `cargo xtask installer`)は、組む前に前者を行い、組む cargo の起動から rustc の指定を渡す環境変数を外し、組んだ後に後者を行う。
//! この検査が見ないもの: 機能の指定が組む側と食い違う変更は、同じ定数から引数を作ることで防ぐが、`cargo build` の別の入口(手で打つコマンド)は見ない。
//! 参照: `_doc/設計/試遊のDLLの実装の設計.md` の3.5、`_doc/設計/試遊.md` の判断3と判断4

#[path = "本番の漏れの検査/本番のビルドdef.rs"]
mod 本番のビルドdef;
#[path = "本番の漏れの検査/本番の漏れerrordef.rs"]
mod 本番の漏れerrordef;
#[path = "本番の漏れの検査/禁じるdlldef.rs"]
pub(crate) mod 禁じるdlldef;
#[path = "本番の漏れの検査/禁じるクレートdef.rs"]
mod 禁じるクレートdef;
#[path = "本番の漏れの検査/組む環境の固定.rs"]
mod 組む環境の固定;
#[path = "本番の漏れの検査/解決したクレートdef.rs"]
mod 解決したクレートdef;

use std::process::ExitCode;

pub(crate) use 本番のビルドdef::本番のビルド;
pub(crate) use 本番の漏れerrordef::本番の漏れError;
pub(crate) use 組む環境の固定::rustcの指定の環境変数を外す;

/// 本番のビルドの2つとも、依存の解決に禁じるクレートが無いことを確かめる。1つが落ちても、もう1つは確かめて報告する。
pub fn 本番の漏れを検査する() -> ExitCode {
    let mut 落ちたビルドの数 = 0usize;
    for ビルド in 本番のビルド::全部 {
        if let Err(理由) = ビルド.check依存の解決に禁じるクレートが無いこと() {
            eprintln!("[xtask] {理由}");
            落ちたビルドの数 += 1;
        }
    }
    if 落ちたビルドの数 == 0 {
        println!("[xtask] release-leak-check 成功");
        ExitCode::SUCCESS
    } else {
        eprintln!("[xtask] release-leak-check: 本番のビルド{}件で、依存の解決の検査が落ちた", 落ちたビルドの数);
        ExitCode::FAILURE
    }
}
