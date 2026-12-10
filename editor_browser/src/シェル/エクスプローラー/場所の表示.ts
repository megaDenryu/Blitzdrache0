import { DivC } from 'sengen-ui'
import type { 場所 } from '../モデル/プロジェクトの木/場所.ts'
import { 場所のクラス } from './style.css.ts'

// 場所の表示とは、新しく作る・名前を付けて保存するときに、打った名前をどのフォルダーの下へ置くかを示す1行のことである。木の直下に1つだけ置き、木でフォルダーを押した結果がすぐ見えるようにする。
export class 場所の表示 extends DivC {
    constructor() {
        super({ class: 場所のクラス })
    }

    場所を置く(場所: 場所): this {
        return this.setTextContent(場所.表示の文())
    }
}
