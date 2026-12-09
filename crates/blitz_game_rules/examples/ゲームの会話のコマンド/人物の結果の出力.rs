//! 人物の結果の出力。JSON の人物1人の欄は、`judge-scenes` の人物の欄と同じ名前と形である。ベイクした台本の人物は全員が配置されているため、「配置」の欄は常に true になる。

use serde_json::{Value, json};

use crate::人物の結果::人物の結果;
use crate::会話の出力::{会話の行list, 会話をjsonにする};

impl 人物の結果 {
    /// この人物の結果を JSON にする。当たった場面が無いときは、場面番号・居場所・様子が null になり、話しかけられないときは、1回目と2回目に出る会話が null になる。
    pub(super) fn to_json(&self) -> Value {
        json!({
            "人物の識別子": self.識別子.文字列(),
            "名前": self.名前.文字列(),
            "配置": true,
            "判定": self.判定の名前,
            "場面番号": self.場面番号,
            "居場所": self.居場所,
            "様子": self.様子,
            "1回目に出る会話": 会話をjsonにする(self.一回目の会話.as_deref()),
            "2回目に出る会話": 会話をjsonにする(self.二回目の会話.as_deref()),
        })
    }

    /// この人物の結果を、人が読む行のListにする。
    pub(super) fn to行list(&self) -> Vec<String> {
        let mut 行list = vec![format!("人物 {} {}(配置あり): {}", self.識別子.文字列(), self.名前.文字列(), self.判定の名前)];
        let Some(場面番号) = self.場面番号 else {
            return 行list;
        };
        行list.push(format!("    場面{場面番号}が当たった"));
        行list.push(format!("    居場所: {}", self.居場所.as_deref().unwrap_or("(書いていない)")));
        行list.push(format!("    様子: {}", self.様子.as_deref().unwrap_or("(書いていない)")));
        for (見出し, 会話) in [("1回目に出る会話", &self.一回目の会話), ("2回目に出る会話", &self.二回目の会話)] {
            if let Some(読む行list) = 会話 {
                行list.extend(会話の行list(見出し, 読む行list, "    "));
            }
        }
        行list
    }
}
