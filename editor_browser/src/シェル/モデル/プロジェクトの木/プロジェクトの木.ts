import { エクスプローラーのフォルダーの中身, type エクスプローラーのフォルダー } from './エクスプローラーのフォルダー.ts'
import type { エクスプローラーのファイル } from './エクスプローラーのファイル.ts'
import type { 木の位置 } from './木の位置.ts'
import { 位置Map } from './位置Map.ts'

// プロジェクトの木とは、プロジェクトの中身の返事(フォルダーとファイルの平らな2つの列)から組んだ、フォルダーの入れ子と、位置から項目を探す表のことである。
// 入れ子は通信の形にせず、ブラウザが開閉と選択を持つために、木の組み立てが組む。
export class プロジェクトの木 {
    // 空の木とは、まだ中身を取得していないか、取得に失敗したときの、項目が1つも無い木のことである。
    static readonly 空 = new プロジェクトの木(new エクスプローラーのフォルダーの中身(), new 位置Map(), new 位置Map())

    private readonly 見出しList: readonly string[]

    constructor(
        private readonly 直下の中身: エクスプローラーのフォルダーの中身,
        private readonly フォルダー表: 位置Map<エクスプローラーのフォルダー>,
        private readonly ファイル表: 位置Map<エクスプローラーのファイル>,
    ) {
        const 見出しSet = new Set(ファイル表.値List().map((ファイル) => ファイル.種類の見出し()))
        this.見出しList = [...見出しSet].sort((左, 右) => 左.localeCompare(右, 'ja'))
    }

    直下(): エクスプローラーのフォルダーの中身 {
        return this.直下の中身
    }

    フォルダーを探す(位置: 木の位置): エクスプローラーのフォルダー | undefined {
        return this.フォルダー表.探す(位置)
    }

    ファイルを探す(位置: 木の位置): エクスプローラーのファイル | undefined {
        return this.ファイル表.探す(位置)
    }

    // 木に出てくるファイルの種類の見出しを、重複なく集めたものである。種類の絞り込みの候補になる。
    ファイルの種類の見出しList(): readonly string[] {
        return this.見出しList
    }
}
