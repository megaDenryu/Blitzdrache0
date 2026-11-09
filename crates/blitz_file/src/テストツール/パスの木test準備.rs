//! パスの木の回帰テストの準備。担当するのは、テストのために宣言した木と、テストごとのディレクトリの作り直しである。

#![allow(clippy::unwrap_used)]

use crate::絶対ディレクトリパス;

crate::パスの木! {
    /// テストのための木。
    pub(crate) テストの木 {
        /// 目録。
        目録: ファイル = "catalog.blitzcatalog",
        /// 生成物。
        生成物(&'static str): ファイルの雛形 = "{}.blitzasset",
        /// 台帳のディレクトリ。
        台帳: ディレクトリ(台帳の木) = "ledger" {
            /// 公開完了印。
            公開完了印: ファイル = "published.marker",
        },
    }
}

crate::パスの木! {
    /// 中身を別の宣言から使う子のディレクトリを持つ木。
    pub(crate) 外の子を持つ木 {
        /// 中身を書かず、別の宣言の構造体を使う子のディレクトリ。
        外の子: ディレクトリ(外で宣言した子の木) = "outer_child",
    }
}

crate::パスの木! {
    /// 外の子を持つ木が使う、別に宣言した子のディレクトリの中身。
    pub(crate) 外で宣言した子の木 {
        /// 子のディレクトリの中のファイル。
        中のファイル: ファイル = "inner.txt",
    }
}

// テストごとに別のディレクトリを、プロセスの番号を名前に入れてOSの一時ディレクトリの下へ作り直す。
pub(crate) fn テストディレクトリを作り直す(テストの名前: &str) -> 絶対ディレクトリパス {
    let ディレクトリ = std::env::temp_dir().join(format!("blitz_file_path_tree_{}_{テストの名前}", std::process::id()));
    if ディレクトリ.exists() {
        std::fs::remove_dir_all(&ディレクトリ).unwrap();
    }
    std::fs::create_dir_all(&ディレクトリ).unwrap();
    絶対ディレクトリパス::try_from起動引数(ディレクトリ).unwrap()
}
