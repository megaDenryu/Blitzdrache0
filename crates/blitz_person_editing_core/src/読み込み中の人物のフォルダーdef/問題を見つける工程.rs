//! @explain 問題を見つける工程: 読み終えたフォルダーから、識別子の重なりと配置の参照先の問題を見つける。
//!
//! 受け取るのは読み込み中のフォルダーで、返すのは見つけた問題の List である。呼び出し元は中身を知らずに呼べる。

use std::collections::BTreeMap;

use super::読み込み中の人物のフォルダー;
use crate::{人物のフォルダーの問題, 人物の識別子, 人物定義};

impl 読み込み中の人物のフォルダー {
    // @explain @contract 同じ識別子を持つファイルが2つ以上あれば、識別子ごとに1件の問題にする。人物のファイルは識別子の昇順に並べ終えている。
    pub(super) fn find識別子の重なり(&self) -> Vec<人物のフォルダーの問題> {
        self.人物のファイルlist
            .chunk_by(|左, 右| 左.識別子() == 右.識別子())
            .filter(|同じ識別子の組| 同じ識別子の組.len() >= 2)
            .map(|同じ識別子の組| 人物のフォルダーの問題::識別子が重なる {
                識別子: 同じ識別子の組[0].識別子().clone(),
                ファイルlist: 同じ識別子の組.iter().map(|ファイル| ファイル.ファイル().clone()).collect(),
            })
            .collect()
    }

    // @explain @contract 配置の参照先と、書き添えた名前と、2回置かれた人物を調べる。参照先は、読めないファイルが無いときだけ確認する。
    pub(super) fn find配置の問題(&self, 参照先を確認するか: bool) -> Vec<人物のフォルダーの問題> {
        let Some(配置ファイル) = &self.配置ファイル else {
            return Vec::new();
        };
        let mut 問題list = Vec::new();
        let mut 人物ごとの配置番号map: BTreeMap<&人物の識別子, Vec<usize>> = BTreeMap::new();
        for (位置, 配置) in 配置ファイル.配置list().iter().enumerate() {
            let 配置番号 = 位置 + 1;
            match (self.find人物定義(配置.識別子()), 配置.名前()) {
                (None, _) if 参照先を確認するか => 問題list.push(人物のフォルダーの問題::配置がフォルダーに無い人物を指す {
                    識別子: 配置.識別子().clone(), 配置番号
                }),
                (Some(人物), Some(配置の名前)) if 配置の名前 != 人物.名前() => {
                    問題list.push(人物のフォルダーの問題::配置の名前が人物の名前と合わない {
                        識別子: 配置.識別子().clone(),
                        配置の名前: 配置の名前.clone(),
                        人物の名前: 人物.名前().clone(),
                        配置番号,
                    });
                }
                _ => {}
            }
            人物ごとの配置番号map.entry(配置.識別子()).or_default().push(配置番号);
        }
        for (識別子, 配置番号list) in 人物ごとの配置番号map.into_iter().filter(|(_, 配置番号list)| 配置番号list.len() >= 2) {
            問題list.push(人物のフォルダーの問題::人物が複数回置かれた {
                識別子: 識別子.clone(), 配置番号list
            });
        }
        問題list
    }

    // @explain 識別子の昇順に並べ終えた人物のファイルから、識別子が合う人物定義を探す。
    fn find人物定義(&self, 識別子: &人物の識別子) -> Option<&人物定義> {
        let 位置 = self.人物のファイルlist.binary_search_by(|ファイル| ファイル.識別子().cmp(識別子)).ok()?;
        self.人物のファイルlist.get(位置).map(|ファイル| ファイル.読んだ人物定義().定義())
    }
}
