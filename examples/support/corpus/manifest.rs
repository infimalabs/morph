//! Exact downloaded bytes; no corpus data is embedded in the checkout.

pub(crate) const PER_SPEAKER: usize = 8;
const SPEAKERS: [&str; 4] = ["bdl", "slt", "jmk", "awb"];

pub(crate) const ARCTIC: Manifest = Manifest {
    name: "arctic",
    size: 3_324_596,
    sha256: "f1809cca4c2de3791959563020189d207d0644ccd763f3478bc6dfc91c4cfaeb",
    license: "CMU ARCTIC distribution terms (http://festvox.org/cmu_arctic/cmu_arctic/cmu_us_bdl_arctic/COPYING)",
    source: Source::Arctic,
};
pub(crate) const OCCUPANCY: Manifest = Manifest {
    name: "occupancy",
    size: 335_713,
    sha256: "4ae3f46aa98eedff564a9f6924d1635173e2fd2c816004342a9be93076d3a81a",
    license: "CC BY 4.0 (https://doi.org/10.24432/C5X01N)",
    source: Source::Occupancy,
};
pub(crate) const TRACE: Manifest = Manifest {
    name: "trace",
    size: 19_174_574,
    sha256: "2e9ca905103f863e04f1fdab565c552e5ad557ea676c210fb59babe7578790f9",
    license: "CC BY 4.0 (https://github.com/google/cluster-data/blob/HEAD/ClusterData2011_2.md)",
    source: Source::Trace,
};
pub(crate) const HELIOS: Manifest = Manifest {
    name: "helios",
    size: 36_437_672,
    sha256: "3d22a5f6c0ae669e2fcbfe4200fa9c48664507bc397c677bad8f085222c032ac",
    license: "SenseTime Helios, CC BY 4.0 (https://doi.org/10.1145/3458817.3476223)",
    source: Source::Helios,
};
pub(crate) const NASA: Manifest = Manifest {
    name: "nasa",
    size: 37_309_988,
    sha256: "9bc37efe236172716b0b9afa4026b79bb5a53d47fd141df9694d33b4c6f86e41",
    license: "Internet Traffic Archive, freely redistributable (https://ita.ee.lbl.gov/html/contrib/NASA-HTTP.html)",
    source: Source::Nasa,
};
pub(crate) const SEATTLE: Manifest = Manifest {
    name: "seattle",
    size: 82_748,
    sha256: "6a550a766d8f98e04c3159d515904a23c7697a0e8607796af206fa6418ac049b",
    license: "City of Seattle, public domain (https://data.seattle.gov/d/65db-xm6k)",
    source: Source::Seattle,
};
pub(crate) const MOTION: Manifest = Manifest {
    name: "motion",
    size: 14_300_536,
    sha256: "8c31d07a539aecb0a629cc4039e478b4f32e1f42b337601fb402285e67f4e7d4",
    license: "Perera et al., CC BY 4.0 (https://doi.org/10.26180/24515092.v4)",
    source: Source::Motion,
};

pub(super) const SEATTLE_MONTHS: [&str; 4] = ["01", "04", "07", "10"];

pub(super) const MOTION_URL: &str = "https://ndownloader.figshare.com/files/43079680";

pub(crate) const RENNES: Manifest = Manifest {
    name: "rennes",
    size: 180_305,
    sha256: "38722b460d5d1d921c808990021021c844b03ab3d2405354dfdc48bc5d362d21",
    license: "Pierre Haessig, Grid voltage analysis, CC BY 4.0 (https://creativecommons.org/licenses/by/4.0/)",
    source: Source::Rennes,
};
/// The first 4 MiB of RTE's `DATA_S.npz`, whose whole is 2,046,096,841 bytes.
pub(crate) const FAULTS: Manifest = Manifest {
    name: "faults",
    size: 4_194_304,
    sha256: "4c6355201e59d40d645f2ce218a924c7b1c348e3b002039e8c9574c49d43488f",
    license: "Corentin Presvôts and Thibault Prevost, Database of Voltage and Current Sample \
              Values from the French Electricity Transmission Grid, Réseau de Transport \
              d'Electricité (RTE), France, 2024, \
              https://github.com/rte-france/digital-fault-recording-database/; ODbL 1.0 \
              (https://opendatacommons.org/licenses/odbl/1-0/)",
    source: Source::Faults,
};
pub(crate) const BATTERY: Manifest = Manifest {
    name: "battery",
    size: 142_542,
    sha256: "a58b7334893bf7a8c171dd5225ecdfefc1c0f03a336f6f762a41bc4d996f1695",
    license: "NOAA/NOS CO-OPS, public domain (https://www.tidesandcurrents.noaa.gov/disclaimers.html)",
    source: Source::Battery,
};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Source {
    Arctic,
    Occupancy,
    Trace,
    Helios,
    Nasa,
    Seattle,
    Motion,
    Rennes,
    Faults,
    Battery,
}

#[derive(Clone, Copy)]
pub(crate) struct Manifest {
    pub name: &'static str,
    pub size: u64,
    pub sha256: &'static str,
    pub license: &'static str,
    pub source: Source,
}

pub(crate) struct Object {
    pub file: String,
    pub url: String,
    /// Fetch only this many leading bytes, by an HTTP range request.
    pub prefix: Option<u64>,
}

pub(crate) fn arctic() -> impl Iterator<Item = (usize, [Object; 2])> {
    SPEAKERS.into_iter().flat_map(|speaker| {
        (1..=PER_SPEAKER).map(move |utt| {
            let stem = format!("arctic_a{utt:04}");
            let pair = ["wav", "lab"].map(|ext| Object {
                file: format!("{speaker}-{stem}.{ext}"),
                url: format!("http://festvox.org/cmu_arctic/cmu_arctic/cmu_us_{speaker}_arctic/{ext}/{stem}.{ext}"),
                prefix: None,
            });
            (utt, pair)
        })
    })
}

impl Manifest {
    pub fn objects(self) -> Vec<Object> {
        match self.source {
            Source::Arctic => arctic().flat_map(|(_, pair)| pair).collect(),
            Source::Occupancy => vec![Object {
                file: "occupancy.zip".into(),
                url: "https://archive.ics.uci.edu/static/public/357/occupancy+detection.zip".into(),
                prefix: None,
            }],
            Source::Trace => (1..=122)
                .map(|part| {
                    let file = format!("part-{part:05}-of-00500.csv.gz");
                    Object {
                        url: format!(
                            "https://storage.googleapis.com/clusterdata-2011-2/job_events/{file}"
                        ),
                        file,
                        prefix: None,
                    }
                })
                .collect(),
            Source::Helios => vec![Object {
                file: "helios.zip".into(),
                url: concat!(
                    "https://raw.githubusercontent.com/S-Lab-System-Group/HeliosData/",
                    "159f0caeec16600b9b6017862952a36aae01c43f/data.zip"
                )
                .into(),
                prefix: None,
            }],
            Source::Nasa => ["Jul", "Aug"]
                .map(|month| {
                    let file = format!("NASA_access_log_{month}95.gz");
                    Object {
                        url: format!("https://ita.ee.lbl.gov/traces/{file}"),
                        file,
                        prefix: None,
                    }
                })
                .into(),
            Source::Seattle => SEATTLE_MONTHS
                .map(|month| Object {
                    file: format!("seattle-{month}.csv"),
                    url: format!(concat!(
                        "https://data.seattle.gov/resource/65db-xm6k.csv?",
                        "%24select=date%2Cfremont_bridge%2Cfremont_bridge_nb%2Cfremont_bridge_sb",
                        "&%24where=date+%3E%3D+%272024-{0}-01T00%3A00%3A00%27",
                        "+AND+date+%3C+%272024-{0}-22T00%3A00%3A00%27",
                        "&%24order=date+ASC&%24limit=600"
                    ), month),
                    prefix: None,
                })
                .into(),
            Source::Motion => vec![Object {
                file: "S01.zip".into(),
                url: MOTION_URL.into(),
                prefix: None,
            }],
            Source::Rennes => vec![Object {
                file: "Grid_volt_3ph_2025-10-08.csv".into(),
                url: concat!(
                    "https://raw.githubusercontent.com/pierre-haessig/grid-voltage/",
                    "5684ea0e9f326c66ca4f7bf3eaf623a300e9bdbf/data/Grid_volt_3ph_2025-10-08.csv"
                )
                .into(),
                prefix: None,
            }],
            Source::Faults => vec![Object {
                file: "DATA_S.npz.prefix".into(),
                url: concat!(
                    "https://media.githubusercontent.com/media/rte-france/",
                    "digital-fault-recording-database/",
                    "71df0a896a729fec86969b5297894b8f32ca3df3/DATA_S.npz"
                )
                .into(),
                prefix: Some(4_194_304),
            }],
            Source::Battery => vec![Object {
                file: "8518750-2023H1.csv".into(),
                url: concat!(
                    "https://api.tidesandcurrents.noaa.gov/api/prod/datagetter?",
                    "begin_date=20230101&end_date=20230630&station=8518750&product=hourly_height",
                    "&datum=MLLW&time_zone=gmt&units=metric&application=morph&format=csv"
                )
                .into(),
                prefix: None,
            }],
        }
    }
}

// UCI members read by the cache and the occupancy replay: file, rows, bytes, SHA-512.
pub(crate) type Text = (&'static str, usize, u64, &'static str);
pub(crate) const TRAIN: Text = (
    "datatraining.txt",
    8_143,
    596_674,
    "0f3f6dcff2d219d227e89e7b650078a3c7ba6631c7981a7594954bee41e76158f72374702b9e3a573b600a873ebc4a45ce7a4abbfa3d3854be84ad0f7049d194",
);
pub(crate) const BACK: Text = (
    "datatest.txt",
    2_665,
    200_766,
    "c1e3c4f44b2bf4b143457876f97af37c513f15b24f5f3db2d7f7352b48a5b2366ccbd1bb00f2dddb7d3032bbeb538250e48f9ea669049f601ac77ddce7d7d509",
);
pub(crate) const FORWARD: Text = (
    "datatest2.txt",
    9_752,
    699_664,
    "652508bc92738c033f81e6815cd04b369626d97b5bbc9516e345b5da9f820e7dd0291dba7f363a435d6d2e6c6e637651f8e4d9d37b88ddae26879d5d591a9486",
);
