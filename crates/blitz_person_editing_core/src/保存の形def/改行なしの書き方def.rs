//! @explain 改行なしの書き方: 配列を `["a", "b"]`、オブジェクトを `{ "鍵": 値, "鍵2": 値 }` の形に、改行せず1行で書く JSON の整え方。

use std::io;

use serde_json::ser::Formatter;

/// @explain @contract 改行なしの書き方とは、配列とオブジェクトを改行せず1行で書く JSON の整え方のことである。要素と欄の区切りは `, ` で、オブジェクトは中括弧の内側に空白を1つずつ置く。欄の無いオブジェクトは `{}` と書く。
#[derive(Default)]
pub(super) struct 改行なしの書き方 {
    欄を書き始めたオブジェクトlist: Vec<bool>, // 開いている入れ子のオブジェクトごとに、欄を1つ以上書き始めたか。
}

impl Formatter for 改行なしの書き方 {
    fn begin_array_value<W>(&mut self, 書き先: &mut W, 先頭か: bool) -> io::Result<()>
    where
        W: ?Sized + io::Write,
    {
        if 先頭か { Ok(()) } else { 書き先.write_all(b", ") }
    }

    fn begin_object<W>(&mut self, 書き先: &mut W) -> io::Result<()>
    where
        W: ?Sized + io::Write,
    {
        self.欄を書き始めたオブジェクトlist.push(false);
        書き先.write_all(b"{")
    }

    fn end_object<W>(&mut self, 書き先: &mut W) -> io::Result<()>
    where
        W: ?Sized + io::Write,
    {
        let 欄を書いたか = self.欄を書き始めたオブジェクトlist.pop().unwrap_or(false);
        書き先.write_all(if 欄を書いたか { b" }" } else { b"}" })
    }

    fn begin_object_key<W>(&mut self, 書き先: &mut W, 先頭か: bool) -> io::Result<()>
    where
        W: ?Sized + io::Write,
    {
        if let Some(書き始めたか) = self.欄を書き始めたオブジェクトlist.last_mut() {
            *書き始めたか = true;
        }
        書き先.write_all(if 先頭か { b" " } else { b", " })
    }

    fn begin_object_value<W>(&mut self, 書き先: &mut W) -> io::Result<()>
    where
        W: ?Sized + io::Write,
    {
        書き先.write_all(b": ")
    }
}
