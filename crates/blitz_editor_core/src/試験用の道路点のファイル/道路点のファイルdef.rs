//! 試験用の利用者の編集ファイル。道路点は塗りの格子の升の番号で位置を持ち、点が載った升は泥に塗られる。
//! 泥の被覆は、泥に塗る前にその升にあった塗りを覚え、点が去った升を元の塗りへ戻すために使う。編集のあいだだけ持ち、保存しない。
#![cfg(test)]
#![allow(clippy::unwrap_used)]

use crate::{保存できるファイル, 保存の内容, 指摘の内容, 是正方法, 検査した件数, 検査できるファイル, 検査の指摘, 検査の観測結果, 重大度};

pub(super) const 塗りの升の数: usize = 8;
const 泥: u8 = 9;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct 道路点のファイル {
    pub(super) 点の列: Vec<usize>,
    pub(super) 塗り: Vec<u8>,
    pub(super) 泥の被覆: Vec<Option<u8>>,
}

impl 道路点のファイル {
    // 升ごとに違う塗りから始め、焼き直しが元の塗りへ正しく戻したかを値で見分けられるようにする。
    pub(super) fn 点の無いファイル() -> Self {
        Self {
            点の列: Vec::new(),
            塗り: (1..=8).collect(),
            泥の被覆: vec![None; 塗りの升の数],
        }
    }

    // 点が去った升を泥の被覆が覚えている塗りへ戻し、点が新しく載った升の塗りを泥の被覆に覚えてから泥に塗る。
    pub(super) fn 道の下を焼き直したファイルを返す(mut self) -> Self {
        for 升 in 0..塗りの升の数 {
            let 点が載っている = self.点の列.contains(&升);
            match (点が載っている, self.泥の被覆[升]) {
                (false, Some(元の塗り)) => {
                    self.塗り[升] = 元の塗り;
                    self.泥の被覆[升] = None;
                }
                (true, None) => {
                    self.泥の被覆[升] = Some(self.塗り[升]);
                    self.塗り[升] = 泥;
                }
                (false, None) | (true, Some(_)) => {}
            }
        }
        self
    }
}

#[derive(Debug, thiserror::Error)]
#[error("保存の内容の長さが道路点のファイルの形と合わない")]
pub(super) struct 道路点のファイルの読み込みError;

impl 保存できるファイル for 道路点のファイル {
    type 保存の内容の読み込みError = 道路点のファイルの読み込みError;

    fn to保存の内容(&self) -> 保存の内容 {
        let mut バイト列 = vec![u8::try_from(self.点の列.len()).unwrap()];
        バイト列.extend(self.点の列.iter().map(|升| u8::try_from(*升).unwrap()));
        バイト列.extend(&self.塗り);
        保存の内容::new(バイト列)
    }

    fn try_from保存の内容(内容: &保存の内容) -> Result<Self, 道路点のファイルの読み込みError> {
        let (点の数, 残り) = 内容.バイト列().split_first().ok_or(道路点のファイルの読み込みError)?;
        let 点の数 = usize::from(*点の数);
        if 残り.len() != 点の数 + 塗りの升の数 {
            return Err(道路点のファイルの読み込みError);
        }
        let 点の列 = 残り[..点の数].iter().map(|升| usize::from(*升)).collect();
        Ok(Self {
            点の列,
            塗り: 残り[点の数..].to_vec(),
            泥の被覆: vec![None; 塗りの升の数],
        })
    }
}

impl 検査できるファイル for 道路点のファイル {
    type 指摘の位置 = usize;

    // 同じ升に2つの点が重なっていれば、後の点を警告として指す。
    fn 検査する(&self) -> 検査の観測結果<usize> {
        let 指摘の並び = (0..self.点の列.len())
            .filter(|添字| self.点の列[..*添字].contains(&self.点の列[*添字]))
            .map(|添字| {
                検査の指摘::new(
                    重大度::警告,
                    添字,
                    指摘の内容::try_new(format!("道路点{添字}が前の点と同じ升にある")).unwrap(),
                    是正方法::try_new("点を隣の升へ動かす".to_string()).unwrap(),
                )
            })
            .collect();
        検査の観測結果::new(指摘の並び, 検査した件数::new(self.点の列.len()))
    }
}
