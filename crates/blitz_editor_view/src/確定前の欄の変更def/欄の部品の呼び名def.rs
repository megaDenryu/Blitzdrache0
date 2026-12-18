//! @explain @purpose 欄の部品の呼び名: 欄の部品を、読む人と SengenEgui に対して名指す文字の組。画面の読み上げの道具が欄を呼ぶ名前と、数の欄の前に添える文字と、同じ画面に値の欄が2つ以上あっても重ならないための識別子の前置きである。
//! 3つは同じ部品について常に揃って渡るので、1つの値にまとめて部品を組む関数へ渡す。3軸の1つの欄の読み上げの名前と数の前置きは、軸の表記から作る(`from読み上げの見出しと軸の表記`)ので、文字を借りずに持つ。

use std::borrow::Cow;

// @explain 欄の部品の呼び名とは、欄の部品の読み上げの名前と、数の欄の前置きと、SengenEgui の識別子の前置きの組のことである。前置きは、無ければ添えない。
#[derive(Debug, Clone)]
pub(super) struct 欄の部品の呼び名<'呼び名> {
    読み上げの名前: Cow<'呼び名, str>,
    数の前置き: Option<Cow<'呼び名, str>>,
    識別子の前置き: Option<Cow<'呼び名, str>>,
}

impl<'呼び名> 欄の部品の呼び名<'呼び名> {
    // @explain 読み上げの名前から作る。前置きは無い。
    pub(super) fn from読み上げの名前(読み上げの名前: &'呼び名 str) -> Self {
        Self {
            読み上げの名前: Cow::Borrowed(読み上げの名前),
            数の前置き: None,
            識別子の前置き: None,
        }
    }

    // @explain 3軸の1つの欄の呼び名。読み上げの名前は、読み上げの見出しの後ろに軸の表記を添えた名前であり、数の欄の前置きは、軸の表記の後ろに空白を添えた文字である。
    pub(super) fn from読み上げの見出しと軸の表記(読み上げの見出し: &str, 軸の表記: &str) -> Self {
        Self {
            読み上げの名前: Cow::Owned(format!("{読み上げの見出し} {軸の表記}")),
            数の前置き: Some(Cow::Owned(format!("{軸の表記} "))),
            識別子の前置き: None,
        }
    }

    // @purpose SengenEgui の識別子の前置きを置き換えた呼び名。同じ画面に値の欄が2つ以上あっても、部品の識別子が重ならないために使う。
    #[must_use]
    pub(super) fn with識別子の前置き(self, 識別子の前置き: &'呼び名 str) -> Self {
        Self {
            識別子の前置き: Some(Cow::Borrowed(識別子の前置き)),
            ..self
        }
    }

    // @explain 画面の読み上げの道具が欄を呼ぶ名前。
    pub(super) fn 読み上げの名前(&self) -> &str {
        &self.読み上げの名前
    }

    // @explain 数の欄の前に添える文字。無ければ添えない。
    pub(super) fn 数の前置き(&self) -> Option<&str> {
        self.数の前置き.as_deref()
    }

    // @explain 部品の識別子の本体に、前置きがあればそれを前に付けた識別子。
    pub(super) fn 部品の識別子(&self, 本体: String) -> String {
        match &self.識別子の前置き {
            Some(前置き) => format!("{前置き} {本体}"),
            None => 本体,
        }
    }
}
