//! パスの置き換え: 配る実行ファイルへ埋まるソースのパス(panic の位置情報)のうち、ビルドした計算機に固有の頭のフォルダを、短い表記へ置き換える rustc の指定1つ。
//! 参照: xtask/src/インストーラーの組み立て/リリースのビルドの指定の定義.rs(置き換えの並びを決める側)。

use std::path::PathBuf;

/// 置き換え後の表記とは、置き換えたフォルダが何であったかを示す、実行ファイルに残る短い表記の種類のことである。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum 置き換え後の表記 {
    利用者のフォルダ,
    Cargoのフォルダ,
    リポジトリの一つ上のフォルダ,
    リポジトリルート,
}

impl 置き換え後の表記 {
    /// 実行ファイルに残る表記。利用者の名前やリポジトリの置き場所を含まない。
    fn 表記(self) -> &'static str {
        match self {
            Self::利用者のフォルダ => "~",
            Self::Cargoのフォルダ => "cargo",
            Self::リポジトリの一つ上のフォルダ => "..",
            Self::リポジトリルート => ".",
        }
    }
}

/// パスの置き換えとは、ビルドした計算機の上のフォルダ1つと、それを置き換えた後の表記の組のことである。
#[derive(Debug)]
pub(super) struct パスの置き換え {
    元のフォルダ: PathBuf,
    置き換え後: 置き換え後の表記,
}

impl パスの置き換え {
    pub(super) fn 生成する(元のフォルダ: PathBuf, 置き換え後: 置き換え後の表記) -> Self {
        Self { 元のフォルダ, 置き換え後 }
    }

    #[cfg(test)]
    pub(super) fn 置き換え後(&self) -> 置き換え後の表記 {
        self.置き換え後
    }

    /// この置き換えの元のフォルダが、外側の置き換えの元のフォルダと同じか、その下にあるか。
    pub(super) fn 元のフォルダが外側の元のフォルダの中にあるか(&self, 外側: &パスの置き換え) -> bool {
        self.元のフォルダ.starts_with(&外側.元のフォルダ)
    }

    /// rustc へ渡す指定 `--remap-path-prefix=<元のフォルダ>=<表記>`。
    pub(super) fn rustcへ渡す指定(&self) -> String {
        format!("--remap-path-prefix={}={}", self.元のフォルダ.display(), self.置き換え後.表記())
    }
}
