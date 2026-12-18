//! @explain @purpose @external @see @contract 開発中のビルドの起動: 本体のエディター・開発用のエディター・共有DLL・ゲームのDLLを、同じ指定で1回の cargo 呼び出しにまとめて組む。
//! 開発用のエディター(`blitz_editor_dev`)を同じ cargo の呼び出しで組むのは、本体のエディターと同じ共有DLLと標準ライブラリのDLLを取り込ませ、同じフォルダーで再生できるようにするためである。
//!
//! `--target` にホストのターゲット名を渡すのは、cargo が dylib と MSVC の実行ファイルの名前にハッシュを付けず、渡さないとふだんのビルドと同じ名前のファイルを上書きし合うためである。
//! 渡すと rustc の指定が build script とプロシージャルマクロに掛からず、それらをふだんのビルドと共有できる。
//! 共有DLLは、エディターが feature `試遊` で依存するため、`--package` に並べなくても組まれる。標準エラーは流し、標準出力のJSONを返す。
//! 参照: `_doc/設計/試遊のDLLの実装の設計.md` の3.4と判断6。

use std::process::{Command, Stdio};

use blitz_file::絶対ディレクトリパス;

use super::cargoの出力def::Cargoの出力;
use super::ホストのターゲット名def::ホストのターゲット名;
use super::外部の道具の呼び出しdef::外部の道具の呼び出し;
use super::外部の道具の呼び出しerror::外部の道具の呼び出しError;
use crate::インストーラーの組み立て::{エディターの実行ファイルのクレート, パッケージ名def::パッケージ名};
use crate::エディターの開発用の実行ファイルのクレート名::エディターの開発用の実行ファイルのクレート名;
use crate::開発中のビルドだけのクレート名::ゲームのDLLのクレート名;

/// @explain @purpose 開発中のビルドだけが rustc へ渡す指定。標準ライブラリをDLLにし、panic をDLLの境目をまたいで巻き戻せる形にする。
const 子へ渡すRUSTCの指定: &str = "-C prefer-dynamic -C panic=unwind";
/// @explain 共有DLLに依存してエディターを組む、エディターの feature の名前。
const エディターの試遊の機能: &str = "試遊";
/// @explain 本体のエディターの feature `試遊` を有効にする、開発用のエディターの feature の名前。
const 開発用のエディターの試遊の機能: &str = "試遊";
/// @explain ゲームのDLLのクレートが持つ、エディターの画面へ状態を見せる処理を組む feature の名前。
const ゲームのDLLのエディターの機能: &str = "editor";
/// @explain ゲームのDLLのクレートの名前(裁定待ちの語)。
const ゲームのDLLのクレート: パッケージ名 = パッケージ名::from定数(ゲームのDLLのクレート名);

pub(super) struct 開発中のビルドの起動<'参照> {
    ホスト: &'参照 ホストのターゲット名,
    リポジトリ: &'参照 絶対ディレクトリパス,
}

impl<'参照> 開発中のビルドの起動<'参照> {
    pub(super) fn new(ホスト: &'参照 ホストのターゲット名, リポジトリ: &'参照 絶対ディレクトリパス) -> Self {
        Self { ホスト, リポジトリ }
    }

    /// @explain @external cargo に開発中のビルドを1回組ませ、標準出力(1行に1つのJSON)を返す。
    pub(super) fn try_組む(&self) -> Result<Cargoの出力, 外部の道具の呼び出しError> {
        let エディター = エディターの実行ファイルのクレート::クレート名();
        let 開発用のエディター = エディターの開発用の実行ファイルのクレート名;
        let mut 命令 = Command::new("cargo");
        命令
            .current_dir(self.リポジトリ.外部の道具へ渡すパス())
            .args(["build", "--target"])
            .arg(self.ホスト)
            .arg("-p")
            .arg(&エディター)
            .arg("--features")
            .arg(format!("{エディター}/{エディターの試遊の機能}"))
            .arg("-p")
            .arg(&開発用のエディター)
            .arg("--features")
            .arg(format!("{開発用のエディター}/{開発用のエディターの試遊の機能}"))
            .arg("-p")
            .arg(ゲームのDLLのクレート)
            .arg("--features")
            .arg(format!("{ゲームのDLLのクレート名}/{ゲームのDLLのエディターの機能}"))
            .args(["--message-format", "json-render-diagnostics"])
            .env("RUSTFLAGS", 子へ渡すRUSTCの指定)
            .stderr(Stdio::inherit());
        println!(
            "> RUSTFLAGS=\"{子へ渡すRUSTCの指定}\" cargo build --target {} -p {エディター} --features {エディター}/{エディターの試遊の機能} -p {開発用のエディター} --features {開発用のエディター}/{開発用のエディターの試遊の機能} -p {ゲームのDLLのクレート} --features {ゲームのDLLのクレート名}/{ゲームのDLLのエディターの機能}",
            self.ホスト
        );
        外部の道具の呼び出し::new(Cargoの出力::道具の名前, 命令).try_read標準出力().map(Cargoの出力::from標準出力)
    }
}
