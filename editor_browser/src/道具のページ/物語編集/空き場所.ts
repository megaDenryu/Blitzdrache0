import { DivC } from 'sengen-ui'
import { 空き場所のクラス } from './style.css.ts'

// 空き場所とは、後から別の部品を入れるために、配置へ先に置いておく空の枠のことである。中身が無い間は何も表示しない。
export class 空き場所 extends DivC {
    constructor() {
        super({ class: 空き場所のクラス })
    }
}
