# Kadr 2.0 • skrócona instrukcja

Na Windows x64 otwórz kadr.exe lub zainstaluj program przez Kadr-Setup. Wersja Portable rozpakowuje aplikację do lokalnego katalogu użytkownika. Do pracy z terminala i CI uruchamiaj bezpośrednio kadr.exe. Wersja Portable jest programem uruchamiającym i nie czeka na wynik eksportu.

## Edytor

- Przeciągnij jeden plik APK lub AAB. Program odczytuje binarny manifest APK lub manifest protobuf modułu base i próbuje pobrać nazwę, identyfikator oraz ikonę PNG/WebP. Z ikony dobiera kolor przewodni. Pole identyfikatora znajdziesz w oknie Publikacja. Przy nierozwiązanym zasobie nazwa pochodzi z ostatniej części identyfikatora. Ikony złożone wyłącznie z warstw XML lub wektorów wymagają dodatkowego PNG. Zachowaj wcześniejsze grafiki przed zastępowaniem.
- Zaznacz slajd. Ctrl+D tworzy kopię, Ctrl+V zastępuje obraz. Możesz też wybrać Publikacja → Wklej obraz ze schowka. Alt ze strzałką zmienia kolejność. Przytrzymaj G poza polem tekstowym, aby zobaczyć podział na trzy części oraz marginesy 5%. Siatka nie trafia do PNG. Ctrl+Z cofa, Ctrl+Y ponawia.
- Publikacja → Pobierz z ADB uruchamia narzędzie adb z PATH. Wymaga jednego autoryzowanego urządzenia lub wyboru przez ANDROID_SERIAL. Zrzut zastępuje aktywny obraz. Kadr wysyła żądanie trybu demo, godziny 12:00, baterii 100%, Wi-Fi i ukrycia powiadomień. Po zrzucie wysyła polecenie wyjścia i przywraca ustawienie zezwolenia. Niektóre nakładki i zegarki ignorują polecenia. Obejrzyj zrzut przed publikacją. Przy odłączeniu telefonu w trakcie użyj ustawień programistycznych urządzenia, aby wyłączyć tryb demo.
- Kadr zapisuje zmieniony projekt w tle co około minutę w %TEMP%\Kadr-Recovery. Po awarii wybierz Publikacja → Otwórz folder kopii awaryjnych. Otwórz najnowszy plik .kadr i zapisz go pod własną nazwą. Kopie zawierają oryginały zrzutów. Usuń niepotrzebne kopie samodzielnie. Folder tymczasowy może zostać wyczyszczony przez system.
- Podgląd przechowuje do czterech ostatnich teł z ramką i obrazem. Zmiana podpisu przy zachowaniu tego samego układu korzysta z gotowej warstwy.

## Tłumaczenia i eksport

W oknie Publikacja zapisz szablon tekstów. Skopiuj sekcję pl-PL pod innym kodem języka, przetłumacz wartości i zachowaj liczbę slajdów oraz ich kolejność. Maksymalnie 80 znaków nazwy lub tytułu oraz 140 znaków sloganu lub podpisu dodatkowego. Wybierz kod i wczytaj jeden język albo użyj JSON → ZIP wszystkich języków. Zawartość aplikacji widoczna w samym zrzucie pozostaje bez zmian. Program nie wysyła tekstów do usług zewnętrznych. Pliki teksty.json i fastlane.zip nie są nadpisywane. Do ponownego eksportu wskaż pusty folder.

Przykłady dla PowerShell w katalogu z plikiem kadr.exe

```powershell
.\kadr.exe sample --out demo.kadr | Out-Host
.\kadr.exe texts demo.kadr --out teksty.json | Out-Host
.\kadr.exe export demo.kadr --out .\dist | Out-Host
.\kadr.exe export demo.kadr --out .\dist-ja --images .\zrzuty --texts teksty.json | Out-Host
if ($LASTEXITCODE -ne 0) { throw 'Eksport nie powiódł się' }
```

Opcja --images zastępuje na czas eksportu obrazy o identycznych nazwach plików w płaskim katalogu. Brakujące obrazy pozostają osadzone w projekcie. Przygotuj unikalne nazwy. Opcja --texts tworzy ZIP z katalogiem fastlane/metadata/android i podfolderami języków. Tablet trafia do tenInchScreenshots, telefon do phoneScreenshots, zegarek do wearScreenshots. Kadr odkłada Chromebooki oddzielnie w chromebook/. Nie przesyła plików do sklepu. Wersja bez --texts tworzy katalog z PNG.

Eksport ogranicza liczbę slajdów i rozmiar PNG, kontroluje wymiary, zapisuje ikonę RGBA oraz pozostałe pliki RGB. Przezroczystość w zrzucie zegarka zostaje spłaszczona na czerni. PNG powstaje od nowa z deklaracją sRGB i bez EXIF. Nie jest wykonywana pełna konwersja nietypowych profili ICC. To kontrola techniczna plików. Kompletność wpisu, liczbę wymaganych grafik i treść należy sprawdzić w konsoli sklepu.

Źródła wymagają folderu pp-core obok kadr-github. Do kompilacji Windows uruchom build_release.ps1. W zestawie z kodem znajduje się też przykład dwujęzycznego JSON.
