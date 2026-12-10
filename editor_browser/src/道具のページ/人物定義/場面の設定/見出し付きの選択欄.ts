import { div, DivC } from 'sengen-ui'
import type { SelectC } from 'sengen-ui'
import { 欄の枠のクラス, 欄の見出しのクラス } from './style.css.ts'

// 見出し付きの選択欄とは、見出しの文と、選ぶ欄(選択欄か、ボタンの列)を縦に組んだ部品のことである。
export class 見出し付きの選択欄 extends DivC {
    constructor(見出し: string, 欄: DivC | SelectC) {
        super({ class: 欄の枠のクラス })
        this.childs([div({ class: 欄の見出しのクラス, text: 見出し }), 欄])
    }
}
