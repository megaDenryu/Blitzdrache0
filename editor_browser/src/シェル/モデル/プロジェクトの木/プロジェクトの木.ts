import type { プロジェクトの中身の返事, プロジェクトフォルダーからの相対パスの表記 } from '../../../生成/Webの契約.ts'
import type { 木のファイル, 木のフォルダー, 木のフォルダーの中身 } from './木の項目.ts'
import { 木の組み立て, type 組み上がった木 } from './木の組み立て.ts'
import { 種類の見出し } from './項目の文.ts'

// プロジェクトの木とは、プロジェクトの中身の返事(フォルダーとファイルの平らな2つの列)から組んだ、フォルダーの入れ子と、位置から項目を引く表のことである。
// 入れ子は通信の形にせず、ブラウザが開閉と選択を持つために、ここで組む。
export class プロジェクトの木 {
    // 空の木とは、まだ中身を取得していないときの、項目が1つも無い木のことである。
    static readonly 空 = new プロジェクトの木({ 直下: { フォルダーList: [], ファイルList: [] }, フォルダーMap: new Map(), ファイルMap: new Map() }, [])

    private constructor(
        private readonly 組み上がり: 組み上がった木,
        private readonly 種類の見出しList: readonly string[],
    ) {}

    static 作る(返事: プロジェクトの中身の返事): プロジェクトの木 {
        const 組み立て = new 木の組み立て()
        返事.フォルダーlist.forEach((位置) => 組み立て.フォルダーを足す(位置))
        返事.ファイルlist.forEach((ファイル) => 組み立て.ファイルを足す(ファイル.位置, ファイル))
        const 見出しList = [...new Set(返事.ファイルlist.map((ファイル) => 種類の見出し(ファイル.種類)))].sort((左, 右) => 左.localeCompare(右, 'ja'))
        return new プロジェクトの木(組み立て.並べて組み上げる(), 見出しList)
    }

    直下(): 木のフォルダーの中身 {
        return this.組み上がり.直下
    }

    フォルダーを探す(位置: プロジェクトフォルダーからの相対パスの表記): 木のフォルダー | undefined {
        return this.組み上がり.フォルダーMap.get(位置)
    }

    ファイルを探す(位置: プロジェクトフォルダーからの相対パスの表記): 木のファイル | undefined {
        return this.組み上がり.ファイルMap.get(位置)
    }

    // 木のファイルに出てくる種類の見出しの、重複の無い並びである。種類の絞り込みの候補になる。
    ファイルの種類の見出しList(): readonly string[] {
        return this.種類の見出しList
    }
}
