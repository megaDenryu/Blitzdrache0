//! 読み込み中の声のフォルダー: 声のファイルを1つずつ読んでいる途中の、まだ全部の問題を並べていない状態。
//!
//! 1つのファイルが読めなくても止めず、見つかった問題をすべてまとめる(`_doc/設計/声の再生の最小の通しの実装の設計.md` の判断3)。名前の誤りと中身の誤りは、同じファイルでも両方並べる。

use std::collections::BTreeMap;

use blitz_audio::音の波形;
use blitz_file::絶対ファイルパス;
use blitz_rpg_conversation::台詞の識別子;

use crate::{声のフォルダーのreadError, 声のフォルダーの問題, 読んだ声のフォルダー};

pub(crate) struct 読み込み中の声のフォルダー {
    声map: BTreeMap<台詞の識別子, 音の波形>,
    問題list: Vec<声のフォルダーの問題>,
}

impl 読み込み中の声のフォルダー {
    pub(crate) fn new() -> Self {
        Self {
            声map: BTreeMap::new(),
            問題list: Vec::new(),
        }
    }

    // 名前が台詞の識別子で、中身が WAV として読めれば声に加え、どちらかが違えば、違うほうの問題を全部加える。
    pub(crate) fn 声のファイルを加える(&mut self, ファイル: 絶対ファイルパス, バイト列: &[u8]) {
        let 台詞 = 台詞の識別子::try_parse16桁の16進文字列(&ファイル.拡張子を除いたファイル().名前の表記());
        let 波形 = 音の波形::try_from_wavのバイト列(バイト列);
        match (台詞, 波形) {
            (Ok(台詞), Ok(波形)) => {
                self.声map.insert(台詞, 波形);
            }
            (台詞, 波形) => {
                if let Err(理由) = 台詞 {
                    self.問題list.push(声のフォルダーの問題::名前が台詞の識別子でない { ファイル: ファイル.clone(), 理由 });
                }
                if let Err(理由) = 波形 {
                    self.問題list.push(声のフォルダーの問題::WAVを読めない { ファイル, 理由 });
                }
            }
        }
    }

    pub(crate) fn 問題を加える(&mut self, 問題: 声のフォルダーの問題) {
        self.問題list.push(問題);
    }

    // 問題が1つも無ければ読んだ声のフォルダーを、あれば問題を全部並べた失敗を返す。
    pub(crate) fn try_読み終える(self) -> Result<読んだ声のフォルダー, 声のフォルダーのreadError> {
        if self.問題list.is_empty() {
            Ok(読んだ声のフォルダー::from確認済みの声map(self.声map))
        } else {
            Err(声のフォルダーのreadError::new(self.問題list))
        }
    }
}
