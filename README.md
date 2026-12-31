> **Wersja 2.0.0** • [Nowe funkcje i uruchomienie](README-2.0.md). Do kompilacji wymagany jest sąsiedni folder pp-core.

# Kadr

Lokalny edytor materiałów graficznych do **Google Play** dla systemu Windows — napisany w **Rust** (`egui` / `eframe`, `tiny-skia`, `ab_glyph`, `image`). Tworzy gotowe zestawy PNG bez chmury i bez wysyłania obrazów na zewnętrzne serwery.

> **English summary:** Local-first Windows desktop editor built in Rust for generating Google Play Store screenshots, feature graphics, and app icons with 18 built-in styles, 18 SIL OFL fonts (full Polish diacritics support), and a multi-monitor system-wide screen eyedropper.

## Główne funkcje

- **Eksport do Google Play jednym kliknięciem** — zrzuty dla telefonu (pion/poziom), tabletu, laptopa i Wear OS, baner promocyjny `1024 × 500` oraz ikona `512 × 512`.
- **18 gotowych styli** — m.in. `Zorza`, `Sorbet`, `Orbita`, `Fala`, `Papier`, `Studio`, `Neon`, `Szkło`, `Zachód`, `Pryzmat`, `Minimal`, `Koral`, `Noc`, `Plan`, `Miedź`, `Świt`, `Szmaragd`, `Monochrom` (6 podstawowych + rozwijana lista wszystkich 18).
- **18 wbudowanych czcionek OFL** — m.in. `DM Sans`, `Manrope`, `Inter`, `Poppins`, `Montserrat`, `Plus Jakarta`, `Outfit`, `Rubik`, `Space Grotesk`, `Sora`, `Nunito`, `Raleway`, `Oswald`, `Playfair`, `JetBrains Mono`, `Work Sans`, `Fira Sans`, `Lora` (podgląd każdej nazwy w jej własnym kroju + pełna obsługa znaków `ą ć ę ł ń ó ś ź ż`).
- **Systemowa pipeta ekranowa (`Pipeta`)** — pobiera kolor z dowolnego miejsca na ekranie (również na wielu monitorach), z powiększoną lupą 13×13 px, odczytem `#RRGGBB` / `RGB` oraz precyzyjnym ruchem strzałkami co 1 piksel.
- **Pliki projektów `.kadr`** — przechowują ustawienia i osadzone oryginały obrazów; zapis atomowy przez plik tymczasowy.
- **Własny instalator, deinstalator i wersja Portable** (`installer/`) — lekkie archiwum SFX z weryfikacją integralności SHA-256 i powiązaniem rozszerzenia `.kadr`.

## Wymagania i kompilacja (Windows x64)

Wymagane: [Rust](https://rustup.rs/) (Cargo) oraz Visual Studio Build Tools z Windows SDK (albo MinGW-w64).

```powershell
# Testy i kompilacja aplikacji
cargo test --locked --release
cargo build --locked --release

# Pełny pakiet wydania: kadr.exe + Kadr-Setup-2.0.0.exe + Kadr-Portable-2.0.0.exe
.\build_release.ps1
```

Gotowe pliki znajdziesz w `target\release\kadr.exe` oraz w katalogu `dist\`. Szczegółowa obsługa programu znajduje się w pliku [START.txt](START.txt).

## Struktura projektu

- `src/app.rs` — logika aplikacji, skróty klawiszowe, import, okna modalne i animacja startowa.
- `src/editor.rs`, `src/widgets.rs` — układ interfejsu (ciemny motyw `#000000` z akcentem `#BFFA67`) i kontrolki.
- `src/eyedropper.rs` — natywna systemowa pipeta ekranowa Win32/GDI z lupą.
- `src/render.rs`, `src/draw.rs` — kompozycje 18 styli, ramki urządzeń i typografia 18 fontów OFL.
- `src/project.rs`, `src/export.rs` — format `.kadr`, walidacja wymiarów i eksport PNG.
- `src/win_chrome.rs` — zaokrąglone rogi i czarna ramka okna DWM w Windows 11.
- `installer/` — samodzielny instalator, deinstalator i pakowarka SFX (`kadr-packager`, `kadr-setup`, `kadr-portable`).
- `fonts/` — czcionki SIL Open Font License 1.1 wraz z plikami `OFL.txt`.

## Polityka podpisywania kodu (Code Signing Policy)

Aby ułatwić weryfikację integralności plików wykonywalnych oraz integrację z **SignPath Foundation**:

- **Źródło wydań:** oficjalne pliki wykonywalne powstają wyłącznie z publicznego kodu w tym repozytorium za pomocą GitHub-hosted runners (`windows-latest`) w workflow `.github/workflows/release.yml`.
- **Publikacja i kontrola zmian:** wydania są wyzwalane wyłącznie z tagów wersji `v*` na gałęzi głównej po przeglądzie kodu.
- **Role:** Autor / Maintainer i Reviewer odpowiadają za kod, weryfikację zmian oraz zatwierdzanie wydań (wymagane MFA na kontach GitHub).
- **Brak prywatnych komponentów:** projekt nie zawiera zamkniętego kodu własnościowego ani telemetrii.
- **Weryfikacja:** do każdego wydania dołączany jest plik `SHA256SUMS.txt`.

## Licencje

Kod projektu udostępniany jest na licencji **MIT** ([LICENSE](LICENSE)). Licencje bibliotek i wbudowanych fontów opisuje [THIRD-PARTY-NOTICES.txt](THIRD-PARTY-NOTICES.txt) oraz pliki `OFL.txt` w `fonts/`.

## Skróty edycji projektu

- **Alt + ← / →** przesuwa aktywny zrzut wraz z podpisem i wariantami urządzeń. Na karcie Wear OS zmienia kolejność wyłącznie w zestawie zegarka. Na końcu listy ruch się zatrzymuje.
- **Ctrl + Z** cofa zmianę projektu. **Ctrl + Y** lub **Ctrl + Shift + Z** ponawia ją. Podczas pisania pole tekstowe obsługuje własne skróty. Aby cofnąć zmianę całego projektu, kliknij poza polem.
- Historia pozostaje w pamięci do otwarcia lub utworzenia kolejnego projektu. Mieści do 32 kroków. Przy wymianie dużych obrazów może być krótsza, ponieważ dodatkowe dane obrazów mają budżet 256 MiB. Zmiany po cofnięciu zastępują wcześniejszą ścieżkę ponawiania.
