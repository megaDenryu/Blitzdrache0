import { span, 配線ポート, type I配線可能 } from 'sengen-ui'
import type { フォルダーの行の内容 } from '../../モデル/プロジェクトの木/行の内容.ts'
import { 行の内容が同じか } from '../../モデル/プロジェクトの木/行の内容が同じか.ts'
import type { 木の位置 } from '../../モデル/プロジェクトの木/木の位置.ts'
import { 行のボタン } from './行のボタン.ts'
import { 開閉の印のクラス, 開閉の状態, 名前のクラス } from './style.css.ts'

export interface Iフォルダーの行配線 {
    on押した(行: フォルダーの行の内容): void
}

// フォルダーの行とは、エクスプローラーのフォルダー1つの行のことである。押すと、開閉して、新しく作る・保存する場所になる。名前の後ろに斜線を付け、開閉の印と選んでいる枠も、色以外で見分けられるようにする。
// 行の部品は位置ごとに1つ作り、内容が変わったときは更新する(作り直さない)。キーボードのフォーカスが、押した後も同じ行に残るためである。
export class フォルダーの行 extends 行のボタン implements I配線可能<Iフォルダーの行配線> {
    readonly 行の種類 = 'フォルダー'
    private readonly _配線 = new 配線ポート<Iフォルダーの行配線>('フォルダーの行')
    private 今の行: フォルダーの行の内容

    constructor(行: フォルダーの行の内容) {
        super()
        this.今の行 = 行
        this.childs([span({ class: 開閉の印のクラス }), span({ text: `${行.位置.名前()}/`, class: 名前のクラス })]).onClick(() => this._配線.先.on押した(this.今の行))
        this.反映する(行)
    }

    配線する(配線: Iフォルダーの行配線): this {
        this._配線.配線する(配線)
        return this
    }

    位置(): 木の位置 {
        return this.今の行.位置
    }

    更新する(行: フォルダーの行の内容): this {
        if (行の内容が同じか(this.今の行, 行)) return this
        this.今の行 = 行
        return this.反映する(行)
    }

    private 反映する(行: フォルダーの行の内容): this {
        return this.見た目を置く(行.深さ, 行.選ばれているか)
            .setAttribute('aria-expanded', String(行.開いているか))
            .toggleAttribute(開閉の状態.attribute, 行.開いているか, 開閉の状態.value.開いている)
    }
}
