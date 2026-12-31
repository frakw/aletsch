# Android App（實驗版）

[← 回到首頁](../README.md) · [English](en/android-app.md)

不用電腦，直接在手機上備份 LINE 聊天。需要 Android 8 以上。

目前還沒有現成的安裝檔，要自己[建置](#建置)。

## 怎麼用

1. 打開 Aletsch，按「開啟無障礙設定」，在系統設定裡啟用 Aletsch。
2. 回到 App，按「開始」。
3. 切換到 LINE，打開要備份的聊天。
4. 等它讀完，過程中不要碰螢幕。

想提早結束，離開 LINE 或按「停止」，已經讀到的內容會存下來。

Android 13 以上可能會擋住第 1 步。請到 Aletsch 的「應用程式資訊」頁，從選單選「允許受限制的設定」，再試一次。

## 備份檔在哪裡

檔案存在 App 自己的資料夾：`Android/data/aletsch.app/files/`。你也可以在 App 裡另存一份到其他位置。

App 沒有網路權限，備份檔不會離開手機。

## 很長的聊天

LINE 讀太多舊訊息會當掉，所以 App 讀到一定的數量會先停下來。以我們測試的手機來說，大約是 3,600 行。要接著備份：

1. 把 LINE 完全關掉，再重新打開。
2. 在 Aletsch 按「我已經重開 LINE」。
3. 回到 LINE 的同一個聊天，按右上角的搜尋，再按月曆，選擇備份檔寫的那一天。
4. 在 Aletsch 按「從畫面上這裡繼續往回讀」，再切回 LINE。

各段會自動接成一份。如果接不起來，會另存成一個新檔案，檔名帶有日期。

## 先試試看

App 裡的「試讀」會用一個虛構的聊天跑一次，不需要打開 LINE。

## 限制

- 一次備份一個聊天，只有文字。
- 沒有截圖核對，也不能保留聊天畫面。
- 只有 LINE 表情貼的訊息，有些讀不到表情的名稱。

準確度的測試結果見[準確度與已知限制](accuracy.md#android-app)。

## 建置

需要 JDK 17 以上、Python 3（含 `cryptography` 套件），以及 Android 命令列工具裡的 `r8.jar`。不需要 Android Studio。

```
cd android-app
./test.sh                             # 執行測試，不需要手機
R8_JAR=/path/to/r8.jar ./build.sh     # 產生 aletsch.apk
```
