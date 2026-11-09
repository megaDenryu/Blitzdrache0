import { div, DivC, 表示切替 } from 'sengen-ui'
import { お知らせ欄のクラス } from './style.css.ts'

// お知らせ欄とは、操作の結果(基準が古くて断られた・保存した・開けなかったなど)を並べる欄のことである。押すと全部消える。
export class お知らせ欄 extends DivC {
    constructor() {
        super({ class: お知らせ欄のクラス })
        this.映す([])
    }

    映す(文List: readonly string[]): this {
        this.clearChildren().childs(文List.map((文) => div({ text: 文 })))
        if (文List.length > 0) this.child(div({ text: '押すとすべて閉じる' }))
        return this.toggleAttribute(表示切替.attribute, 文List.length === 0, 表示切替.value.hidden)
    }
}
