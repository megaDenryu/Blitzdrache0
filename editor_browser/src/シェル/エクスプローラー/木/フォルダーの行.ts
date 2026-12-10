import { button, div, LV2HtmlComponentBase, span, 配線ポート, type DivC, type I配線可能 } from 'sengen-ui'
import type { フォルダーの行の内容 } from '../../モデル/プロジェクトの木/行の内容.ts'
import { 深さの変数, 開閉の印のクラス, 開閉の状態, 行のボタンのクラス, 行の外枠のクラス, 選択の状態, 名前のクラス } from './style.css.ts'

export interface Iフォルダーの行配線 {
    on押した(): void
}

// フォルダーの行とは、木のフォルダー1つの行のことである。押すと、開閉して、新しく作る・保存する場所になる。名前の後ろに斜線を付け、開閉の印と選んでいる枠も、色以外で見分けられるようにする。
export class フォルダーの行 extends LV2HtmlComponentBase implements I配線可能<Iフォルダーの行配線> {
    protected _componentRoot: DivC
    private readonly _配線 = new 配線ポート<Iフォルダーの行配線>('フォルダーの行')

    constructor(行: フォルダーの行の内容) {
        super()
        this._componentRoot = (
            div({ class: 行の外枠のクラス }).child(
                button({ class: 行のボタンのクラス })
                    .childs([span({ class: 開閉の印のクラス }), span({ text: `${行.名前}/`, class: 名前のクラス })])
                    .setCssVariable(深さの変数, String(行.深さ))
                    .setAttribute('aria-expanded', String(行.開いているか))
                    .toggleAttribute(開閉の状態.attribute, 行.開いているか, 開閉の状態.value.開いている)
                    .toggleAttribute(選択の状態.attribute, 行.選ばれているか, 選択の状態.value.選択中)
                    .onClick(() => this._配線.先.on押した()))
        )
    }

    配線する(配線: Iフォルダーの行配線): this {
        this._配線.配線する(配線)
        return this
    }
}
