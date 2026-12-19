import type { 道具の種類の名前 } from '../../生成/Webの契約.ts'
import type { 型を消した登録 } from '../道具のページの契約/index.ts'

// 道具のページの登録簿とは、道具の種類の名前から、その道具のページの登録を参照する台帳のことである。コンポジションルートが1回だけ作り、シェルは中身を書き換えない。
export class 道具のページの登録簿 {
    private readonly 登録Map = new Map<道具の種類の名前, 型を消した登録>()

    constructor(登録List: readonly 型を消した登録[]) {
        for (const 登録 of 登録List) {
            if (this.登録Map.has(登録.道具の種類の名前)) {
                throw new Error(`道具の種類の名前「${登録.道具の種類の名前}」のページが二重に登録された`)
            }
            this.登録Map.set(登録.道具の種類の名前, 登録)
        }
    }

    探す(道具: 道具の種類の名前): 型を消した登録 | undefined {
        return this.登録Map.get(道具)
    }

    登録されているか(道具: 道具の種類の名前): boolean {
        return this.登録Map.has(道具)
    }
}
