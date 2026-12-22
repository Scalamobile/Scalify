//! Demo catalogue: invented artists, albums and playlists.
use egui::Color32;

#[derive(Clone)]
pub struct Track {
    pub title: String,
    pub artist: String,
    pub album: String,
    pub secs: u32,
    pub cover: Cover,
}

/// Procedural cover art: a base colour plus two accent blobs and a seed.
#[derive(Clone, Copy)]
pub struct Cover {
    pub base: Color32,
    pub a: Color32,
    pub b: Color32,
    pub seed: u32,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Playlist,
    Album,
    Artist,
}

impl Kind {
    pub fn label(self) -> &'static str {
        match self {
            Kind::Playlist => "Playlist",
            Kind::Album => "Album",
            Kind::Artist => "Artista",
        }
    }
}

#[derive(Clone)]
pub struct Collection {
    pub name: String,
    pub owner: String,
    pub description: String,
    pub kind: Kind,
    pub cover: Cover,
    pub tracks: Vec<usize>,
    pub pinned: bool,
}

pub struct Genre {
    pub name: &'static str,
    pub color: Color32,
}

pub struct Catalog {
    pub tracks: Vec<Track>,
    pub collections: Vec<Collection>,
    pub genres: Vec<Genre>,
}

const fn c(hex: u32) -> Color32 {
    Color32::from_rgb((hex >> 16) as u8, (hex >> 8) as u8, hex as u8)
}

const PALETTES: [[u32; 3]; 12] = [
    [0x2B1E5C, 0xFF6B4A, 0xFFC857],
    [0x0F4C5C, 0x5FD3BC, 0xE36414],
    [0x5C1A33, 0xF26DA1, 0xFFD6E0],
    [0x1D3557, 0x7AB8F5, 0xF1FAEE],
    [0x3A2E1F, 0xE9B44C, 0x9B2915],
    [0x14281D, 0x7CC47F, 0xE8F5A2],
    [0x401F3E, 0xB084CC, 0xF5C2E7],
    [0x22223B, 0x9A8C98, 0xF2E9E4],
    [0x4A1C1C, 0xFF9F1C, 0x2EC4B6],
    [0x102A43, 0x48BB78, 0xFAF089],
    [0x2D0F41, 0x6A4C93, 0x1982C4],
    [0x3D0C11, 0xD4A373, 0xFEFAE0],
];

pub fn cover(i: usize) -> Cover {
    let p = PALETTES[i % PALETTES.len()];
    Cover { base: c(p[0]), a: c(p[1]), b: c(p[2]), seed: (i as u32).wrapping_mul(2654435761) }
}

impl Catalog {
    pub fn demo() -> Self {
        let albums: [(&str, &str, &[(&str, u32)]); 8] = [
            ("Neon Tide", "Marea Blu", &[("Onde di vetro", 214), ("Fari spenti", 188), ("Sale", 241), ("Bassa marea", 199)]),
            ("Città di carta", "Lune Basse", &[("Tram notturno", 176), ("Periferia", 232), ("Origami", 205), ("Semafori", 190)]),
            ("Orbit Club", "Vela Nova", &[("Gravity Kiss", 221), ("Satellite Heart", 203), ("Zero G", 187), ("Moonwalk Disco", 249)]),
            ("Radici", "Elsa Moro", &[("Terra rossa", 262), ("Ulivi", 230), ("Vento di maggio", 211)]),
            ("Low Battery", "Kilo Fox", &[("2%", 158), ("Airplane Mode", 194), ("Reboot", 177), ("Screen Time", 208)]),
            ("Velluto", "Duo Ambra", &[("Mezzanotte", 245), ("Seta", 219), ("Caffè nero", 201)]),
            ("Polaroid", "Aquiloni di Carta", &[("Flash", 183), ("Sviluppo lento", 236), ("Album di famiglia", 224)]),
            ("Frequenze", "Ottavo Piano", &[("Rumore bianco", 198), ("Antenna", 215), ("FM 98.4", 186), ("Interferenze", 227)]),
        ];

        let mut tracks = Vec::new();
        let mut collections = Vec::new();
        for (ai, (album, artist, songs)) in albums.iter().enumerate() {
            let cov = cover(ai);
            let start = tracks.len();
            for (title, secs) in songs.iter() {
                tracks.push(Track {
                    title: title.to_string(),
                    artist: artist.to_string(),
                    album: album.to_string(),
                    secs: *secs,
                    cover: cov,
                });
            }
            collections.push(Collection {
                name: album.to_string(),
                owner: artist.to_string(),
                description: format!("Album · {} brani", songs.len()),
                kind: Kind::Album,
                cover: cov,
                tracks: (start..tracks.len()).collect(),
                pinned: false,
            });
        }

        let n = tracks.len();
        let pick = |step: usize, offset: usize, count: usize| -> Vec<usize> {
            (0..count).map(|i| (offset + i * step) % n).collect()
        };
        let playlists = [
            ("Brani preferiti", "Le canzoni che hai salvato", pick(3, 0, 9), true),
            ("Focus profondo", "Strumentali per concentrarsi", pick(5, 1, 8), true),
            ("Mix del lunedì", "Novità scelte per te ogni settimana", pick(7, 2, 10), false),
            ("Viaggio in auto", "Finestrini giù, volume su", pick(4, 3, 8), false),
            ("Serata lo-fi", "Beat morbidi per la sera", pick(6, 4, 7), false),
            ("Energia mattutina", "Per partire con il piede giusto", pick(2, 5, 9), false),
            ("Pioggia e tè", "Acustico e malinconico", pick(9, 6, 6), false),
            ("Scoperte Indie", "Artisti emergenti da tenere d'occhio", pick(11, 7, 8), false),
        ];
        for (i, (name, desc, t, pinned)) in playlists.into_iter().enumerate() {
            collections.push(Collection {
                name: name.into(),
                owner: "Scalify".into(),
                description: desc.into(),
                kind: Kind::Playlist,
                cover: cover(i + 4),
                tracks: t,
                pinned,
            });
        }

        let artists: Vec<String> = albums.iter().map(|a| a.1.to_string()).collect();
        for (i, artist) in artists.iter().enumerate().take(6) {
            let t: Vec<usize> = (0..n).filter(|&k| &tracks[k].artist == artist).collect();
            collections.push(Collection {
                name: artist.clone(),
                owner: artist.clone(),
                description: "Artista".into(),
                kind: Kind::Artist,
                cover: cover(i + 2),
                tracks: t,
                pinned: false,
            });
        }

        let genres = [
            ("Pop", 0xE0457B), ("Hip-Hop", 0x6A4C93), ("Rock", 0xC0392B), ("Indie", 0x1982C4),
            ("Elettronica", 0x0F9D8A), ("Jazz", 0xB7791F), ("Classica", 0x5A6B7B), ("Lo-fi", 0x8E5572),
            ("Podcast", 0x2F855A), ("Relax", 0x3B5BA5), ("Workout", 0xDD6B20), ("Anni '80", 0x9F3ED5),
        ]
        .into_iter()
        .map(|(name, col)| Genre { name, color: c(col) })
        .collect();

        Self { tracks, collections, genres }
    }
}

pub fn fmt_time(secs: u32) -> String {
    format!("{}:{:02}", secs / 60, secs % 60)
}
