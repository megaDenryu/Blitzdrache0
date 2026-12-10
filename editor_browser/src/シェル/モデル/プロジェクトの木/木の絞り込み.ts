import type { エクスプローラーのファイル } from './エクスプローラーのファイル.ts'
import type { エクスプローラーのフォルダー } from './エクスプローラーのフォルダー.ts'
import type { 木の位置 } from './木の位置.ts'

// 木の絞り込みとは、位置の文字(大文字と小文字を区別せず、位置の表記に含まれるか)と種類の見出しで、木に出す行を絞る条件のことである。2つは両方に当たる行だけを出す。
// 絞り込んでいるときは、当たる行の親のフォルダーを、開閉の状態に依らず開いて出す(行の列挙が決める)。
export class 木の絞り込み {
    static readonly 無し = new 木の絞り込み('', null)

    private constructor(
        private readonly 文字: string,
        readonly 種類の見出し: string | null,
    ) {}

    static 作る(文字: string, 種類の見出し: string | null): 木の絞り込み {
        return new 木の絞り込み(文字.trim().toLowerCase(), 種類の見出し)
    }

    with文字(文字: string): 木の絞り込み {
        return 木の絞り込み.作る(文字, this.種類の見出し)
    }

    with種類の見出し(見出し: string | null): 木の絞り込み {
        return new 木の絞り込み(this.文字, 見出し)
    }

    有効か(): boolean {
        return this.文字 !== '' || this.種類の見出し !== null
    }

    ファイルが当たるか(ファイル: エクスプローラーのファイル): boolean {
        return this.位置が当たるか(ファイル.位置) && (this.種類の見出し === null || ファイル.種類の見出し() === this.種類の見出し)
    }

    // 種類で絞っているときは、フォルダーは種類を持たないので、自分では当たらない(当たる子を持つときだけ出る)。
    フォルダーが当たるか(フォルダー: エクスプローラーのフォルダー): boolean {
        return this.種類の見出し === null && this.位置が当たるか(フォルダー.位置)
    }

    private 位置が当たるか(位置: 木の位置): boolean {
        return 位置.小文字の表記に含むか(this.文字)
    }
}
