import { ButtonC } from 'sengen-ui'
import { 深さの変数, 行のボタンのクラス, 選択の状態 } from './style.css.ts'

// 行のボタンとは、木の1行の押せる部分のことである。深さに応じて字下げし、選んでいる行は色だけに頼らず枠でも示す。
export class 行のボタン extends ButtonC {
    constructor() {
        super({ class: 行のボタンのクラス })
    }

    見た目を置く(深さ: number, 選ばれているか: boolean): this {
        return this.setCssVariable(深さの変数, String(深さ)).toggleAttribute(選択の状態.attribute, 選ばれているか, 選択の状態.value.選択中)
    }
}
