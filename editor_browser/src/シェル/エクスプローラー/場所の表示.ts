import { DivC } from 'sengen-ui'
import type { プロジェクトフォルダーからの相対パスの表記 } from '../../生成/Webの契約.ts'
import { 場所のクラス } from './style.css.ts'

// 場所の表示とは、新しく作る・名前を付けて保存するフォームが、打った名前をどのフォルダーの下へ置くかを示す1行のことである。場所が無い(何も選んでいない)ときは、プロジェクトの直下である。
export class 場所の表示 extends DivC {
    constructor() {
        super({ class: 場所のクラス })
        this.場所を置く(null)
    }

    場所を置く(場所: プロジェクトフォルダーからの相対パスの表記 | null): this {
        return this.setTextContent(場所 === null ? '場所: プロジェクトの直下' : `場所: ${場所}/`)
    }
}
