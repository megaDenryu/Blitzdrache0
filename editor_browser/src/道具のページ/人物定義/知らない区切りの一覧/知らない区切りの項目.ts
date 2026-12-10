import { div, DivC } from 'sengen-ui'
import type { 知らない区切りの表示用の素データ } from '../../../生成/人物定義.ts'
import { 区切りの名前のクラス, 書かれた文字のクラス, 項目のクラス } from './style.css.ts'

// 知らない区切りの項目とは、知らない区切り1つの名前と書かれた文字を、読むだけで出す部品のことである。
// 名前と書かれた文字は、HTML として解釈させず、文字として出す(AI が書いた文に < などが入るため)。
export class 知らない区切りの項目 extends DivC {
    constructor(区切り: 知らない区切りの表示用の素データ) {
        super({ class: 項目のクラス })
        this.childs([div({ class: 区切りの名前のクラス, text: 区切り.名前 }), div({ class: 書かれた文字のクラス, text: 区切り.書かれた文字 })])
    }
}
