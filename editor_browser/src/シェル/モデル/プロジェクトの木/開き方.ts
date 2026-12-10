import type { 道具の種類の名前 } from '../../../生成/Webの契約.ts'

// 開き方とは、エクスプローラーのファイルを押したとき、道具で開けるか、開けないか(その理由つき)のことである。
export type 開き方 = { 種類: '開ける'; 道具: 道具の種類の名前 } | { 種類: '開けない'; 理由: string }

// 開けないときの理由の文を返す。開けるときは null である。
export function 開けない理由の文(開き方: 開き方): string | null {
    switch (開き方.種類) {
        case '開ける':
            return null
        case '開けない':
            return 開き方.理由
    }
}

export function 開き方が同じか(左: 開き方, 右: 開き方): boolean {
    switch (左.種類) {
        case '開ける':
            return 右.種類 === '開ける' && 左.道具 === 右.道具
        case '開けない':
            return 右.種類 === '開けない' && 左.理由 === 右.理由
    }
}
