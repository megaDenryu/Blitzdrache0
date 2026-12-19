//! @explain @purpose @external @see @contract 開発中のビルドの起動: 試遊のビルドの宣言が名指す、本体のエディター・開発用のエディター・ゲームのDLLのパッケージ(と、エディターが feature `試遊` で依存する共有DLL)を、同じ指定で1回の cargo 呼び出しにまとめて組む。
//! 開発用のエディターを同じ cargo の呼び出しで組むのは、本体のエディターと同じ共有DLLと標準ライブラリのDLLを取り込ませ、同じフォルダーで再生できるようにするためである。
//!
//! 子の cargo は、組むワークスペースのルートを作業フォルダーにして走る。`--target` にホストのターゲット名を渡すのは、cargo が dylib と MSVC の実行ファイルの名前にハッシュを付けず、渡さないとふだんのビルドと同じ名前のファイルを上書きし合うためである。
//! 渡すと rustc の指定が build script とプロシージャルマクロに掛からず、それらをふだんのビルドと共有できる。
//! 共有DLLは、エディターが feature `試遊` で依存するため、`--package` に並べなくても組まれる。標準エラーは流し、標準出力のJSONを返す。
//! 宣言のパッケージごとに `-p <パッケージ> --features <パッケージ>/<機能>` を渡す。エディターと開発用のエディターが同じパッケージなら、`-p` は1回にまとまる。
//! 参照: `_doc/設計/試遊のDLLの実装の設計.md` の3.4と判断6。

use std::process::{Command, Stdio};

use super::cargoの出力def::Cargoの出力;
use super::ホストのターゲット名def::ホストのターゲット名;
use super::外部の道具の呼び出しdef::外部の道具の呼び出し;
use super::外部の道具の呼び出しerror::外部の道具の呼び出しError;
use super::組むワークスペースのルートdef::組むワークスペースのルート;
use super::試遊のビルドの宣言def::試遊のビルドの宣言;

/// @explain @purpose 開発中のビルドだけが rustc へ渡す指定。標準ライブラリをDLLにし、panic をDLLの境目をまたいで巻き戻せる形にする。
const 子へ渡すRUSTCの指定: &str = "-C prefer-dynamic -C panic=unwind";
/// @explain 共有DLLに依存してエディターを組む、エディターの feature の名前。
const エディターの試遊の機能: &str = "試遊";
/// @explain 本体のエディターの feature `試遊` を有効にする、開発用のエディターの feature の名前。
const 開発用のエディターの試遊の機能: &str = "試遊";
/// @explain ゲームのDLLのクレートが持つ、エディターの画面へ状態を見せる処理を組む feature の名前。
const ゲームのDLLのエディターの機能: &str = "editor";

pub(super) struct 開発中のビルドの起動<'参照> {
    ホスト: &'参照 ホストのターゲット名,
    ルート: &'参照 組むワークスペースのルート,
    宣言: &'参照 試遊のビルドの宣言,
}

impl<'参照> 開発中のビルドの起動<'参照> {
    pub(super) fn new(ホスト: &'参照 ホストのターゲット名, ルート: &'参照 組むワークスペースのルート, 宣言: &'参照 試遊のビルドの宣言) -> Self {
        Self { ホスト, ルート, 宣言 }
    }

    /// @explain @external cargo に開発中のビルドを1回組ませ、標準出力(1行に1つのJSON)を返す。
    pub(super) fn try_組む(&self) -> Result<Cargoの出力, 外部の道具の呼び出しError> {
        let 引数list = self.パッケージごとの引数list();
        let mut 命令 = Command::new("cargo");
        命令
            .current_dir(self.ルート.ディレクトリ().外部の道具へ渡すパス())
            .args(["build", "--target"])
            .arg(self.ホスト)
            .args(&引数list)
            .args(["--message-format", "json-render-diagnostics"])
            .env("RUSTFLAGS", 子へ渡すRUSTCの指定)
            .stderr(Stdio::inherit());
        println!("> RUSTFLAGS=\"{子へ渡すRUSTCの指定}\" cargo build --target {} {}", self.ホスト, 引数list.join(" "));
        外部の道具の呼び出し::new(Cargoの出力::道具の名前, 命令).try_read標準出力().map(Cargoの出力::from標準出力)
    }

    /// @explain 宣言のパッケージごとに `-p <パッケージ>` と `--features <パッケージ>/<機能>` を並べる。同じパッケージは1回にまとめ、同じ機能は重ねない。
    fn パッケージごとの引数list(&self) -> Vec<String> {
        let 指定list = [
            (self.宣言.エディターのパッケージ(), エディターの試遊の機能),
            (self.宣言.開発用のエディターのパッケージ(), 開発用のエディターの試遊の機能),
            (self.宣言.ゲームのdllのパッケージ(), ゲームのDLLのエディターの機能),
        ];
        let mut パッケージごとの機能list: Vec<(&str, Vec<&str>)> = Vec::new();
        for (パッケージ, 機能) in 指定list {
            match パッケージごとの機能list.iter_mut().find(|(名前, _)| *名前 == パッケージ) {
                Some((_, 機能list)) if !機能list.contains(&機能) => 機能list.push(機能),
                Some(_) => {}
                None => パッケージごとの機能list.push((パッケージ, vec![機能])),
            }
        }
        パッケージごとの機能list
            .into_iter()
            .flat_map(|(パッケージ, 機能list)| {
                ["-p".to_string(), パッケージ.to_string()]
                    .into_iter()
                    .chain(機能list.into_iter().flat_map(move |機能| ["--features".to_string(), format!("{パッケージ}/{機能}")]))
            })
            .collect()
    }
}
