# not – specyfikacja v1

Dokument dla agenta AI implementującego aplikację · Rust (edition 2024, najnowszy stabilny) · wersja 1.1 · 11 grudnia 2026

## 1. Cel i zakres

`not` to narzędzie CLI + TUI do tworzenia i odtwarzania krótkich dźwięków informacyjnych (sygnały urządzeń, roboty, błędy, ostrzeżenia). Użytkownik układa melodyjki na padach w TUI. Agent AI odtwarza je poleceniem terminalowym, np. `not done`. Projekt jest publiczny (crates.io), ma działać na **Linuxie i Windowsie** (macOS opcjonalnie).

**Słowniczek:** komenda (nazwa CLI wskazująca melodyjkę), melodyjka (gotowy utwór: zestaw padów + zdarzenia), preset (zestaw 12 padów), dźwięk (jeden pad: instrument + nuta + pokrętła), instrument (jedno z wbudowanych brzmień).

**Priorytety:** (1) prostota obsługi, TUI nie ma przypominać syntezatora; (2) efekt „wow” w stylu Nothing Glyph, a nie realizm (kolory terminala, podgląd fali); (3) najpierw działanie, wygląd na końcu. Instalacja ma działać od razu, bez konfiguracji.

**Poza zakresem v1:** MIDI i kontrolery sprzętowe, import własnych plików audio, powiadomienia systemowe, ikona w zasobniku, nieskończone alarmy, rozróżnianie źródeł (`--source`), zdalne granie przez sieć, inne rozmiary siatki niż 3×4 w TUI (format danych je przewiduje).

## 2. Limity (egzekwowane przy wczytaniu danych, imporcie i w TUI)

| Parametr | Wartość |
| --- | --- |
| Pojedynczy dźwięk (nuta wraz z release i ogonem efektów) | 25 ms – 3 s |
| Cała melodia (łącznie z ogonami) | maks. 10 s; domyślne melodyjki fabryczne 1–3 s |
| Powtórzenia (`repeat.count`, melodyjka i komenda) | 1–10 |
| Odstęp między powtórzeniami (`gap_ms`) | 0–5000, liczony od końca dźwięku do początku następnego |
| Tempo | 60–200 BPM |
| Zdarzeń w melodyjce | maks. 128 |
| Kolejka (ustawienie `max_queue`) | domyślnie 10, zakres 1–100 |
| Łączny czas kolejki (`max_queue_seconds`) | domyślnie 120 s, bezpiecznik dodany przeze mnie |
| Nazwa (komenda, melodyjka, preset, dźwięk) | `[a-z0-9_-]`, 1–32 znaków, nie może zaczynać się od `-` |
| Plik importu | maks. 1 MB, maks. 200 melodyjek w paczce |
| Plików w bibliotece | maks. 1000 melodyjek, 1000 presetów i 1000 dźwięków; nadmiar ignorowany z ostrzeżeniem |
| Makropokrętła pada (`tweaks`) | 0–100, tylko znane klucze; brak klucza = wartość domyślna |

Wartości spoza zakresu: dane użytkownika są naprawiane z ostrzeżeniem (clamp), import jest odrzucany z czytelnym błędem. Nigdy nie wolno panikować na złym pliku.

## 3. CLI

Nie ma zarezerwowanych nazw, więc **wszystkie polecenia zarządzające są flagami** (zaczynają się od `-`). Każdy argument bez myślnika to nazwa do grania.

**Rozpoznawanie nazw:** najpierw komenda użytkownika, potem melodyjka użytkownika, potem melodyjka fabryczna.

| Wywołanie | Działanie |
| --- | --- |
| `not` (bez argumentów) | Wypisuje komendy użytkownika, po jednej w linii: `nazwa` lub `nazwa – opis`. Kod 0. |
| `not info` | Dodaje komendę do kolejki i wraca natychmiast. **Cisza przy sukcesie.** |
| `not done question` | Wiele nazw naraz = kilka wpisów w kolejce w tej kolejności. |
| `--repeat N`, `--gap MS`, `--volume 0..1` | Nadpisują ustawienia dla tego wywołania (łańcuch: melodyjka ← komenda ← flaga). |
| `--wait` | Czeka, aż wpis zostanie w całości odegrany (z powtórzeniami). |
| `--stop` | Czyści kolejkę i wycisza bieżący dźwięk (szybki fade-out ok. 20 ms). |
| `--tui` | Uruchamia TUI na pierwszym planie w bieżącym terminalu (blokuje terminal do wyjścia z programu). |
| `--render NAZWA -o plik.wav` | Renderuje melodyjkę do WAV bez odtwarzania. |
| `--export [NAZWA...] -o plik.json` | Eksportuje melodyjki do paczki (bez nazw: wszystkie użytkownika). |
| `--import plik.json [--overwrite]` | Importuje plik (melodyjka, dźwięk, preset lub paczka, po polu `format`). Domyślnie kolizje nazw dostają sufiks `_2`, `_3`. Import melodyjek dokłada komendy o tych samych nazwach, gdy nazwa jest wolna. |
| `--data-dir KATALOG` | Używa wskazanego katalogu danych (to samo robi zmienna `NOT_DATA_DIR`; flaga wygrywa). |
| `--config-path`, `--list-json`, `--help`, `--version` | Pomocnicze (`--config-path` pokazuje wyliczone ścieżki). |

CLI nie ma flag do dodawania ani usuwania komend, dźwięków i presetów; to robi TUI.

**Błędy** (stderr, krótki komunikat po angielsku, żeby agent wiedział, co zrobić):

- Nieznana nazwa: `unknown command or melody 'foo'. available: info, warning, error, …`, kod **1**.
- Komenda bez melodyjki: `command 'x' points to missing melody 'y'`, kod **1**.
- Zły argument lub użycie: kod **1**.
- Brak urządzenia audio lub demon nie wstał: kod **2** (`audio device unavailable`).
- Uszkodzony `config.json`: kod **3** (komunikat ze ścieżką pliku i miejscem błędu; plik nie jest nadpisywany).
- Kolejka pełna: dźwięk pominięty, ostrzeżenie na stderr, kod **0**.

Plik binarny nazywa się `not`. W powłoce **fish** `not` to wbudowane polecenie, więc dodaj drugi `[[bin]]` o tej samej treści (np. `notsound`) i opisz to w README. Nazwa `not` na crates.io jest wolna (sprawdzone 11 grudnia 2026).

Jeśli katalog danych nie istnieje, pierwsze wywołanie (CLI lub TUI) tworzy go z domyślnym zestawem komend (patrz sekcja 9), więc `not info` działa od razu po instalacji.

## 4. Demon i protokół

**Model:** krótko żyjący demon w tym samym pliku binarnym (ukryty tryb `--daemon`). Klient łączy się z lokalnym gniazdem. Gdy demon nie działa, klient uruchamia go odłączonego od terminala (Windows: `CREATE_NO_WINDOW | DETACHED_PROCESS`; Linux: nowa sesja przez `setsid`), przekazując mu wyliczony katalog danych, po czym ponawia połączenie z krótkim backoffem (do ok. 2 s).

- **Transport:** crate `interprocess` (local socket: gniazdo Unix w katalogu danych; named pipe na Windowsie o nazwie pochodzącej od katalogu). Dzięki temu różne katalogi danych mają osobne demony. Przy martwym pliku gniazda po awarii: usuń i zbinduj od nowa.
- **Jedna instancja:** gniazdo służy za blokadę. Gdy dwa klienty uruchomią demona jednocześnie, drugi nie zdoła zająć gniazda i kończy się cicho.
- **Protokół:** JSON w liniach (jedna linia = jedna wiadomość), pole `proto` z numerem wersji. Żądania: `ping`, `play {name, repeat?, gap_ms?, volume?, wait?}`, `stop`, `shutdown`. Odpowiedzi: `{ok:true}` lub `{ok:false, error:"unknown_command", message, available:[…]}`. Dla `wait` demon wysyła później `{event:"finished"}`.
- **Wersje:** `ping` zwraca wersję programu. Przy niezgodności (po aktualizacji) klient prosi stary demon o `shutdown` i uruchamia nowy.
- **Dane:** demon wczytuje `config.json` i potrzebne melodyjki przy każdym `play` (pliki są małe), więc zmiany z TUI działają od razu. Pliki zapisywane atomowo (plik tymczasowy + rename).
- **Cykl życia:** demon trzyma otwarty strumień audio (`cpal`), kolejkę i mikser. Po `idle_timeout_s` (domyślnie 5 s) bez dźwięków i klientów kończy działanie.
- **Audio:** jeden strumień wyjściowy na czas życia demona. Przy braku urządzenia: błąd kod 2. Bluetooth i niektóre karty „zasypiają”, więc dopuść opcjonalne ustawienie `lead_in_ms` (domyślnie 0) dodające ciszę przed pierwszym dźwiękiem.
- **Głośność:** domyślnie 100% (`master_volume = 1.0`), czyli „pełna moc” względem głośności systemowej. Na wyjściu zawsze miękki limiter, bo sumowanie nut inaczej przesterowuje.

## 5. Kolejka (inteligentna)

Każde wywołanie tworzy **wpis** `{melody, repeats_left, gap_ms, volume, last_end}`. Wpisy żyją, dopóki wszystkie powtórzenia nie zostaną odegrane. Nic nie jest przerywane przez nowe polecenia. Wyjątek to `--stop`.

**Zasada kolejności: round-robin po wpisach.**

1. Wpisy tworzą cykl w kolejności nadejścia. Kursor wskazuje następny wpis.
2. Scheduler wybiera pierwszy wpis od kursora, który jest **gotowy** (minął jego `gap_ms` od końca ostatniego odegrania) i nie jest tym samym wpisem, który grał przed chwilą. Wyjątek: jeśli to jedyny wpis z pozostałymi powtórzeniami, gra ponownie po odczekaniu `gap_ms` ciszy.
3. Po odegraniu: `repeats_left -= 1`, kursor przesuwa się za ten wpis, wpis bez powtórzeń jest usuwany.
4. Nowy wpis dołącza na **koniec bieżącej rundy** (tuż przed kursorem), czyli nie wyprzedza oczekujących.
5. Gdy żaden wpis nie jest gotowy, scheduler czeka na najwcześniejszy. Czas gry innych wpisów wlicza się do ich odstępów.

**Przykład wzorcowy (test jednostkowy):** A×5, B×1, C×5 nadchodzą jednocześnie → `A B C A C A C A C A C`. Ten sam wpis nigdy nie gra dwa razy pod rząd, o ile jest inny wpis do zagrania.

**Pozostałe reguły:**

- **Limit kolejki** (`max_queue`, domyślnie 10 wpisów; liczy się wpis, nie powtórzenia): nadmiar jest pomijany z ostrzeżeniem. Dodatkowo bezpiecznik `max_queue_seconds`.
- **Koalescencja:** wpis identyczny (ta sama melodyjka i parametry) z jeszcze nierozpoczętym wpisem w kolejce jest pomijany. Agent w pętli nie zrobi z `info` ściany dźwięku.
- **`--stop`:** czyści całą kolejkę i robi fade-out.
- Scheduler musi działać na abstrakcyjnym zegarze (trait `Clock`), żeby dało się go testować bez audio.

## 6. Model danych

**Katalog danych** (`--data-dir`, potem `NOT_DATA_DIR`, potem crate `directories`, np. `~/.config/not`):

```
<data-dir>/
  config.json       // ustawienia + komendy
  melodies/*.json   // melodyjki użytkownika (nazwa = nazwa pliku)
  presets/*.json    // presety użytkownika (nazwa = nazwa pliku)
  sounds/*.json     // dźwięki użytkownika (nazwa = nazwa pliku)
  daemon.sock       // gniazdo demona (na Windowsie pipe o nazwie od katalogu)
```

**`config.json`:**

```json
{
  "version": 1,
  "settings": {
    "master_volume": 1.0,
    "max_queue": 10,
    "max_queue_seconds": 120,
    "idle_timeout_s": 5,
    "lead_in_ms": 0,
    "metronome": false,
    "keymap": { "3x4": ["q","w","e","r","a","s","d","f","z","x","c","v"] }
  },
  "commands": {
    "done": { "melody": "success-arp" },
    "error": { "melody": "alarm-buzz", "repeat": { "count": 3, "gap_ms": 200 }, "volume": 0.9 }
  }
}
```

**Melodyjka** (`melodies/<nazwa>.json`):

```json
{
  "format": "not-melody",
  "version": 1,
  "description": "Something needs attention",
  "tempo": 140,
  "volume": 1.0,
  "repeat": { "count": 2, "gap_ms": 300 },
  "kit": {
    "grid": [3, 4],
    "pads": [
      { "instrument": "buzz", "note": 57 },
      { "instrument": "buzz", "note": 60, "tweaks": { "brightness": 70, "decay": 40 } }
    ]
  },
  "events": [
    { "start": 0,  "len": 24, "pad": 1 },
    { "start": 48, "len": 48, "pad": 0 }
  ]
}
```

(W prawdziwym pliku `pads` ma dokładnie `rows × cols` wpisów, tu skrócono.)

**Preset** (`presets/<nazwa>.json`): `{ "format": "not-preset", "version": 1, "grid": [3, 4], "pads": [ …ten sam schemat co w melodyjce… ] }`.

**Dźwięk** (`sounds/<nazwa>.json`): `{ "format": "not-sound", "version": 1, "instrument": "blip", "note": 96, "tweaks": { "decay": 80 } }`.

- **Nazwa obiektu to nazwa pliku** bez `.json`; ewentualne pole nazwy w pliku jest ignorowane. W paczce wymiany każdy wpis niesie nazwę.
- **Kopiowanie, nie referencje:** melodyjka i preset przechowują własne kopie padów. Biblioteki to palety do kopiowania, więc współdzielenie nigdy nie psuje zapisanych utworów, a eksport melodyjki to jeden plik.
- **Czas w tickach:** 96 ticków na ćwierćnutę (1/16 = 24 ticki). Zmiana tempa przeskalowuje melodię bez przepisywania zdarzeń. `start` i `len` w tickach, `pad` to indeks 0..11 (wiersz × kolumny + kolumna).
- **Nuty:** numery MIDI (60 = C4). Każdy instrument ma dozwolony zakres, a wartości poza nim są ścinane.
- **Makropokrętła (`tweaks`, opcjonalne):** `level` (głośność pada, domyślnie 100), `brightness`, `decay`, `detune`, `grit`, `pan` (domyślnie 50) oraz `reso` (domyślnie 0). Zakres 0–100; brak klucza to wartość domyślna. Nieznane klucze są ignorowane z ostrzeżeniem, wartości spoza zakresu ścinane.
- **Siatka** jest parametrem (`grid`), v1 TUI obsługuje tylko 3×4. Dane i silnik mają działać dla dowolnych 2×3 … 3×5.
- **Pole `version`** + funkcja migracji. Nieznana nowsza wersja: odmowa z komunikatem, bez nadpisywania.
- **Klawisze** zapisujemy jako znaki/klawisze `crossterm` (małe litery, np. `q`), dopasowywane po `KeyCode`. Układ inny niż QWERTY może wymagać własnej mapy w Settings (v1: best-effort). Mapa jest w ustawieniach, nie w melodyjkach.

## 7. Silnik dźwięku

- **Renderowanie offline:** `render(melody, sample_rate) -> Vec<[f32; 2]>` (stereo, żeby instrumenty mogły dawać „szeroki” efekt wow). Czysta funkcja, bez I/O. Ta sama funkcja służy demonowi, TUI i eksportowi WAV.
- **Determinizm:** szum z generatora z ziarnem (ziarno zależy od melodyjki, pada i zdarzenia). Dwa rendery tej samej melodyjki są bitowo identyczne.
- **Polifonia:** zdarzenia mogą się nakładać. Nuta trwa tyle, ile zdarzenie (`len`), a potem wybrzmiewa wg release instrumentu. Wszystkie nuty mają minimalny atak i release (kilka ms), żeby nie było trzasków.
- **Limit czasu:** render obcina się do 3 s na nutę i 10 s na melodię, końcówkę z fade-outem.
- **Mikser (cpal):** własny, mały. Trzyma aktywne bufory z pozycją, wspiera szybki fade-out przy `--stop` i limiter na wyjściu. Bez alokacji i blokad w callbacku (komunikacja kanałem lub kolejką bez blokad). Bufory renderuje się przy dodaniu do kolejki, w częstotliwości próbkowania urządzenia.
- **Oscylatory** z ograniczonym pasmem (PolyBLEP) dla prostokąta i piły, żeby wysokie tony nie brzmiały brudno.

### Instrumenty (wbudowane, niezmienne w obrębie wersji formatu)

Użytkownik nie widzi parametrów syntezy, wybiera instrument, nutę i najwyżej kilka makropokręteł. Każdy instrument jest strukturą parametrów (nie kodem na sztywno), a pokrętła mapują się na nie w silniku. Poniżej kierunek brzmieniowy, a ostateczne brzmienie dobiera się iteracyjnie na słuch.

| Id | Charakter | Pomysł syntezy |
| --- | --- | --- |
| `blip` | krótki sinusoidalny blip | sinus, szybka obwiednia, jasno, sucho |
| `bell` | dzwonek FM | FM o stosunku 2,4, średni zanik, krótki delay |
| `click` | mechaniczny tik | impuls szumu + krótki korpus tonalny |
| `kick` | miękka stopa 606 | sinus z opadającym tonem + klik, sub |
| `hat` | suchy hat 606 | jasny impuls szumu + wysoki prostokąt, bardzo krótko |
| `chirp` | chirp modemowy | glissando w górę, szybkie vibrato, szum, lekki bitcrush |
| `static` | burst szumu danych | szum + bramkowany tremolem prostokąt, bitcrush |
| `glitch` | cyfrowy glitch | wąski prostokąt, mocny bitcrush, krótki zjazd tonu |
| `square` | jasny lead NES | prostokąt 50%, jasny, lekki bitcrush |
| `triangle` | miękki bas NES | trójkąt, niski filtr, sub |
| `snare` | werbel szumowy | trójkąt + długi impuls szumu |
| `zap` | laser arcade | piła ze zjazdem ~3 oktaw w 0,15 s, szum na ataku |
| `fmbass` | bas FM 16-bit | FM 1:1 z przesterem, sub, punchy |
| `brass` | dęciak FM | piła + lekkie FM, szybki atak, rozstrój |
| `squelch` | kwasowy blip | prostokąt, rezonans + obwiednia odcięcia |
| `tick` | jasny tik | szum i sinus przez filtr górnoprzepustowy |
| `shimmer` | dzwon z chorusem | FM + lekki chorus |
| `pulse` | prostokąt PWM | płynąca szerokość impulsu |
| `robot` | robotyczny blip | prostokąt + ring modulation |
| `riser` | wznoszący blip | sinus ze wznoszeniem tonu |
| `lead` | gruby lead | prostokąt + oktawa w górze |
| `growl` | warczący bas | FM + rezonans, przester, sub |
| `dub` | dubowy trójkąt | delay z wysokim feedbackiem |
| `crack` | soczysty werbel | szum z podtrzymaniem |

Do każdego instrumentu dodaj delikatny element stereo (rozstrojenie lub ping-pong delay), bo to najtańszy sposób na efekt „wow”.

## 8. TUI (ratatui + crossterm, ciemny motyw, angielski)

**Widoki (osobne ekrany, nie jeden zatłoczony):** Manager (komendy i melodyjki użytkownika), Create (tryb skupiony na tworzeniu, bez drzewka), Library (biblioteka fabryczna tylko do odczytu), Settings (okno modalne), Help (okno modalne ze skrótami, klawisz `?`). Przełączanie: `1` Manager, `2` Create, `3` Library, `?` Help, F2 Settings, `q` wyjście (z potwierdzeniem przy niezapisanych zmianach). `q` gra pad w fokusie padów, więc tam wychodzi się przez `Q` (działa wszędzie). Dolny pasek statusu zawsze pokazuje kontekstowe skróty i stan (niezapisane zmiany `●`, daemon, urządzenie audio).

**Manager (widok 1):** dwie zakładki (Tab): Commands i Melodies. Commands: tabela komend (komenda, melodyjka, tempo, zdarzenia, czas, znacznik nadpisań `*`), filtrowanie po nazwie (`/`), podgląd fali wybranej komendy (statyczny wykres ze znaków blokowych, renderowany raz funkcją z sekcji 7) oraz pasek postępu odtwarzania z podziałką taktową. Akcje: Enter edytuje melodyjkę (przejście do Create), `p` podgląd dźwięku, `m` zmiana melodyjki (przeglądarka), `o` nadpisania komendy (repeat/gap/volume), `a` nowa komenda, `d` duplikuj komendę, Delete usuwa komendę (plik melodyjki zostaje). Melodies: melodyjki użytkownika (edycja, duplikowanie, usuwanie plików, eksport). `e` Export JSON, `r` Export WAV, `i` Import (okienko ze ścieżką i podpowiedzią bieżącego katalogu). Nazwa walidowana na bieżąco.

**Pady w trybie Create (3×4):**

- Każdy pad ma instrument (własny kolor) i nutę. Klawisz gra dźwięk natychmiast; kliknięcie myszą też działa, gdy terminal ją wspiera (opcjonalnie, domyślnie włączone).
- Enter na zaznaczonym padzie otwiera okienko (`e` gra pad, więc nie może otwierać): lista instrumentów + nazwa nuty ze zmianą oktawy (`-`/`+`, `PgDn`/`PgUp`). Każda zmiana gra próbkę. Pod spodem sekcja makropokręteł (`k` zwija/rozwija): `level`, `brightness`, `decay`, `detune`, `grit`, `pan`, `reso` jako paski 0–100 (`-`/`+`), zmienione oznaczone `*`, `0` wraca do domyślnej. W trybie kompaktowym (mała wysokość) tryb jednego wiersza: `[`/`]` wybiera parametr, `-`/`+` zmienia wartość. `l` wczytuje dźwięk z biblioteki, `s` zapisuje pad jako dźwięk użytkownika.
- **Wybór presetu:** `t` otwiera listę presetów (fabryczne + użytkownika), Enter kopiuje 12 padów do melodyjki; `T` zapisuje bieżący zestaw jako preset użytkownika.
- **Szybki start zestawu:** wybierz instrument i „mood” (Cheerful, Serious, Alarm, Mysterious), a program rozkłada nuty skali na 12 padów (kolejno: pentatonika durowa, molowa, skala z trytonem, skala całotonowa). Transpozycja całego zestawu (±1 półton, ±oktawa).
- Klawisze: domyślnie `q w e r / a s d f / z x c v` z ustawienia `keymap`. Zmiana w Settings przez „wybierz pad → naciśnij klawisz”, z wykrywaniem konfliktów. Skróty ignorowane, gdy aktywne jest pole tekstowe.
- Podczas odtwarzania melodii odpowiednie pady **rozbłyskują kolorem instrumentu** (efekt zanikający), według listy zdarzeń i czasu od startu.
- Siatka padów **wypełnia dostępną przestrzeń** (elastyczne proporcje w ratatui); komórki rosną i kurczą się razem z oknem, z minimalnym czytelnym rozmiarem, poniżej którego włącza się tryb kompaktowy (skrócone etykiety).

**Tracker (zamiast piano-roll, w trybie Create):**

- Tabela zdarzeń sortowana po czasie, kolumny: Lp., czas (takty + ms), pad, instrument (z kolorem), nuta, długość. Siatka z przyciąganiem: 1/4, 1/8, 1/16, 1/32, wyłączona (klawisz `g` przełącza). Wiersz podsumowania pokazuje całkowity czas i linię limitu 10 s.
- Skróty: `Insert`/`Enter` dodaje zdarzenie w miejscu kursora czasowego, strzałki nawigują, `[`/`]` przesuwa w czasie o krok siatki, `+`/`-` zmienia długość, `,`/`.` (lub `PgUp`/`PgDn`) zmienia pad, Delete usuwa, Ctrl+D duplikuje, `v` zaznacza wiele wierszy (spacja gra i stopuje we wszystkich widokach). **Undo/redo** (Ctrl+Z / Ctrl+Y) jest obowiązkowe.
- Zdarzenie nie może wyjść poza limit 10 s ani nakładać się na ten sam pad w tym samym miejscu. Kursor odtwarzania podświetla bieżące wiersze.

**Nagrywanie (w trybie Create):**

- REC + pady: naciśnięcie klawisza zaczyna zdarzenie, puszczenie ustawia jego długość. Opcjonalny metronom (kliknięcie na dobę) i odliczanie jednego taktu. Tempo ustawia pole 60–200 BPM (`-`/`+`).
- Kwantyzacja do wybranej siatki przy zakończeniu nagrania (domyślnie włączona). Nagrywanie dokłada do istniejących zdarzeń (overdub), a Undo cofa całe nagranie.

**Transport i pola melodyjki (tryb Create):** ▶/■ (spacja), pętla podglądu (`l`), głośność melodyjki, pola `repeat.count` i `gap_ms`, tempo, nazwa (walidowana na bieżąco) i opis, Save (Ctrl+S), Duplicate, Delete, Export (JSON/WAV), Import, nowa melodyjka (`N`). Tab przełącza fokus pady/tracker/transport. Settings: głośność główna, `max_queue`, `idle_timeout_s`, metronom, mapa klawiszy.

**Library (widok 3):** trzy sekcje (Tab): Melodies (27), Presets (5), Sounds (~20), wszystko tylko do odczytu. Melodyjka: `u` „Use as…” kopiuje do użytkownika i dokłada wolną komendę. Preset: `a` wstawia do melodyjki otwartej w Create, `u` kopiuje do presetów użytkownika. Dźwięk: `l` wczytuje do zaznaczonego pada w Create, `u` kopiuje do dźwięków użytkownika.

**Kolory (efekt „wow”):** każdy z 8 instrumentów ma własny kolor; truecolor z fallbackiem do 16 kolorów ANSI, szanuj `NO_COLOR`, tło terminala zostaje przezroczyste (bez wymuszonego tła). Pasek postępu z podziałką taktową, kursor odtwarzania w trackerze i rozbłyski padów. Paleta ma wyglądać dobrze na ciemnym tle i nadawać się na zrzuty do showcase ratatui.

**Małe terminale (responsywność):** minimum 80×24; poniżej pokazuj nakładkę „terminal too small” zamiast łamać układ. Breakpointy: ≥100 kolumn pełny układ, 80–99 tryb kompaktowy (skrócone opisy, węższy tracker, zwinięty podgląd fali). Żadnych sztywnych szerokości, które wychodzą poza ekran; długie teksty ucinaj z `…`. Testuj na 80×24, 100×30 i 120×40.

**Odtwarzanie w TUI** działa na własnym silniku (własny strumień cpal), nie przez demona, żeby pady reagowały natychmiast. Przy każdej zmianie instrumentu lub nuty bufor pada renderuje się z góry (w osobnym wątku), a stuknięcie tylko go uruchamia. Cel: opóźnienie pada poniżej ok. 30 ms (małe bufory audio, natychmiastowe odświeżenie po zdarzeniu klawisza). Uwaga: przy bezpośrednim ALSA drugi proces może nie dostać urządzenia. Przy PipeWire i PulseAudio to nie problem, więc opisz w README.

**Windows:** program ma subsystem konsolowy (CLI musi wypisywać błędy). TUI działa w tym samym oknie konsoli; zalecany Windows Terminal, na starszym conhost kolory spadają do 16.

## 9. Biblioteka fabryczna

Wbudowana w binarkę (`include_str!` z `assets/factory/{melodies,presets,sounds}/*.json`), tylko do odczytu.

**Melodyjki (docelowo 27):** kategorie `info`, `warning`, `error`, `connected`, `disconnected`, `startup`, `shutdown`, `done`, `question`. Po **3 warianty** na kategorię (`<kategoria>-1`, `<kategoria>-2`, `<kategoria>-3`), długość 1–3 s. Mogą używać makropokręteł dla różnorodności. Biblioteka rośnie w recenzowanych partiach.

**Presety (5):** `starter` oraz 4 moods (`cheerful`, `serious`, `alarm`, `mysterious`) zgodne ze skalami z sekcji 8.

**Dźwięki (~20):** 2–3 na instrument, pokazujące zakres makropokręteł.

**Zasady semantyczne** (po sekundzie słychać, co się stało): wznoszące się nuty = połączenie, start, sukces; opadające = rozłączenie, wyłączenie, błąd; jeden powtarzany ton = alarm, uwaga; dysonans (trytony, sekundy małe) = ostrzeżenie; krótka, wznosząca się końcówka = pytanie. Każda kategoria ma być rozpoznawalna po rytmie i kierunku melodii, nie tylko po brzmieniu.

**Pierwsze uruchomienie:** `config.json` dostaje komendę startową dla każdej kategorii, której domyślny wariant fabryczny (`<kategoria>-1`) istnieje (`info`, `question`, `done`, `warning`, `error`, `connected`, `disconnected`, `startup`, `shutdown`). Brakujące warianty nie seedują komend.

## 10. Eksport i import

- **Formaty plików:** `not-melody` (jedna melodyjka), `not-sound` (jeden dźwięk), `not-preset` (jeden preset), `not-bundle` (paczka melodyjek: `{ "format": "not-bundle", "version": 1, "melodies": [ { "name": …, … } ] }`). CLI `--export` zapisuje zawsze paczkę; TUI eksportuje pojedyncze pliki. `--import` rozpoznaje format po polu `format`.
- **Import jest nieufny:** walidacja schematu i wszystkich limitów z sekcji 2, odrzucenie nieznanych instrumentów lub poprawienie na bezpieczną wartość z ostrzeżeniem, nieznane klucze `tweaks` odrzucane z ostrzeżeniem, kolizje nazw rozwiązywane sufiksem lub `--overwrite`. Zły plik nie może zawiesić ani wywrócić aplikacji.
- **WAV:** `hound`, 16-bit stereo, 44,1 kHz, jeden przebieg melodii (bez powtórzeń), z limiterem. Dostępny z TUI (Export → WAV) i CLI (`--render`).

## 11. Struktura projektu i zależności

Jeden crate (lib + bin), feature `tui` włączony domyślnie. `cargo install --no-default-features` daje wersję tylko CLI + demon (mniejszy binarny, bez UI).

```
src/
  main.rs      // punkt wejścia, dispatch CLI / daemon / tui
  model/       // Command, Melody, Preset, Sound, Settings, walidacja, migracje, bundle
  engine/      // oscylatory, filtry, obwiednie, instrumenty, render, limiter, WAV
  audio/       // strumień cpal, mikser
  queue/       // scheduler round-robin, trait Clock
  daemon/      // serwer gniazda, protokół, cykl życia
  cli/         // clap, klient, komunikaty błędów
  tui/         // ratatui, widoki, pady, tracker, undo, settings
assets/factory/{melodies,presets,sounds}/*.json
```

**Zależności** (sprawdź aktualne wersje na crates.io): `cpal`, `serde`, `serde_json`, `clap`, `interprocess`, `directories`, `hound`, `thiserror`/`anyhow`, `ratatui` + `crossterm` (feature `tui`). `rodio` nie jest potrzebny, bo mikser jest własny. W README: `libasound2-dev` do kompilacji na Linuxie. Klawisze przez `crossterm::event::KeyCode`, w tym zdarzenia naciśnięcia i puszczenia (do nagrywania długości) oraz opcjonalna obsługa myszy.

## 12. Testy (agent nie słyszy, więc testy to jego uszy)

- **Scheduler:** przykład A×5, B×1, C×5 → `A B C A C A C A C A C` na sztucznym zegarze. Dodatkowo: nowy wpis w trakcie gry, pojedynczy wpis z odstępem, limit kolejki, koalescencja, `--stop`.
- **Render:** brak NaN i wartości nieskończonych, szczyt ≤ 1,0 po limiterze, pierwsza i ostatnia próbka blisko zera (brak trzasków), długość w granicach 25 ms–10 s (pojedyncza nuta ≤ 3 s), determinizm, brak ciszy (RMS powyżej progu) dla każdego instrumentu i każdej nuty z zakresu; skrajne pokrętła (0 i 100) nie dają NaN ani przesteru.
- **Dane:** round-trip JSON, migracje, clamp wartości, walidacja nazw, mapowania komend (rozpoznawanie komenda → melodyjka użytkownika → fabryka), cień fabryki, fuzzing importu (losowe i uszkodzone pliki nie powodują paniki).
- **Protokół:** test integracyjny z atrapą mikserem: uruchomienie demona, dwa klienty naraz, zła wersja demona, `--wait`, nieznana nazwa i komenda bez melodyjki (komunikaty i kod 1).
- **Biblioteka fabryczna:** każda melodyjka przechodzi walidację i mieści się w 1–3 s (test blokujący dodanie złego pliku); każdy dźwięk i preset przechodzi walidację.
- **Seed:** pierwsze uruchomienie seeduje tylko komendy, których melodyjki istnieją w fabryce; każda seedowana komenda musi się odtwarzać.
- **Narzędzie do odsłuchu:** `--render` generuje WAV-y wszystkich melodyjek fabrycznych, a człowiek słucha i kieruje iteracjami („ten ostrzejszy, ten ciszej”).

## 13. Etapy

1. **Silnik i dane:** model, walidacja, render, instrumenty jako struktury parametrów, makropokrętła, `--render`, testy renderu.
2. **Demon i CLI:** mikser cpal, protokół, scheduler z kolejką, `--stop`, `--wait`, lista komend, komunikaty błędów, seedowanie configu dostępnymi komendami. **Już tu program jest użyteczny dla agenta.**
3. **TUI minimum:** Manager (komendy i melodyjki, podgląd, Save, Duplicate, Delete), tryb Create (pady z odsłuchem, instrument, nuta i makropokrętła padów, wybór presetów, dźwięki, tracker: dodawanie, przesuwanie, długość, usuwanie), ▶, repeat i gap, undo/redo, Help (`?`).
4. **Nagrywanie i komfort:** REC z metronomem i kwantyzacją, rozbłyski padów, mood i transpozycja, mapowanie klawiszy, Settings, kolory instrumentów, tryb kompaktowy na małe terminale, mysz, podgląd fali.
5. **Biblioteka i wymiana:** biblioteka rośnie w małych recenzowanych partiach (partia 1: paleta Nothing; partia 2: chiptune NES; partia 3: arcade; partia 4: FM 16-bit), „Use as…”, eksport/import JSON, eksport WAV.
6. **Finał:** README (instalacja, fish, ALSA, instrukcja dla agenta), dopracowanie wyglądu TUI i zrzuty do showcase, publikacja na crates.io.

**Przykład instrukcji dla agenta (do README):** „Run `not <name>` to play a sound; silence means success, non-zero exit code means error. Run `not` with no arguments to list available names. Use `done` when finished, `question` when you need my answer, `error` on failure.”

## 14. Założenia dodane przeze mnie (do potwierdzenia)

1. Odstęp `gap_ms` jest liczony osobno dla każdego wpisu, a czas gry innych wpisów wlicza się w odstęp (przykład A, C, A, C nie ma ciszy, jeśli odstępy są krótkie).
2. Koalescencja identycznych, jeszcze nierozpoczętych wpisów w kolejce.
3. Kolejka pełna to ostrzeżenie i kod 0, a nie błąd.
4. Bezpiecznik `max_queue_seconds` (120 s) oprócz limitu liczby wpisów.
5. Odstęp `gap_ms` 0–5000 ms, maks. 128 zdarzeń, maks. 1 MB pliku importu.
6. `not` bez argumentów wypisuje tylko komendy użytkownika (melodyjki fabryczne bez komend są w TUI w „Library”).
7. TUI gra na własnym silniku, niezależnie od demona.
8. Stereo w renderze od początku.
9. Gniazdo demona mieszka w katalogu danych; klient przekazuje `--data-dir` demonowi przy starcie, więc różne katalogi mają osobne demony.
10. Import melodyjek dokłada komendy o tych samych nazwach, gdy nazwa jest wolna.
11. Biblioteki działają przez kopiowanie, nie referencje (wybór presetu lub dźwięku kopiuje dane).
12. Nazwa melodyjki, presetu i dźwięku to nazwa pliku bez `.json`.
