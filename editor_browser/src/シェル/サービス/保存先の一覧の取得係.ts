import type { Web通信 } from '../../通信/index.ts'
import type { シェルのモデル } from '../モデル/シェルのモデル.ts'
import { 失敗の文 } from './失敗の文.ts'

// 保存先の一覧の取得係とは、エクスプローラーが映す保存先の一覧を、エディターから取得し直してモデルへ置く係のことである。
export class 保存先の一覧の取得係 {
    private 取得の番号 = 0

    constructor(
        private readonly 通信: Web通信,
        private readonly モデル: シェルのモデル,
    ) {}

    async 取得し直す(): Promise<void> {
        const 番号 = ++this.取得の番号
        const 結果 = await this.通信.保存先を一覧する()
        if (番号 !== this.取得の番号) return
        if (結果.種類 !== '成功') {
            this.モデル.保存先の一覧を置く({ 種類: '取得に失敗した', 理由: 失敗の文('保存先の一覧の取得', 結果) })
            return
        }
        const 返事 = 結果.値
        if (返事.結果 === 'プロジェクトフォルダーが決まっていない') {
            this.モデル.保存先の一覧を置く({ 種類: 'プロジェクトフォルダーが決まっていない' })
            return
        }
        this.モデル.保存先の一覧を置く({ 種類: '一覧', 道具ごと: 返事.道具ごと, 読めずに飛ばした項目の数: 返事.読めずに飛ばした項目の数 })
    }
}
