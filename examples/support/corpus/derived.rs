//! Prepared-file names, maximum sizes and exact digests shared by writer and reader.
use super::manifest::Source;

type Output = (&'static str, u64, &'static str);
const TRACE: [Output; 1] = [(
    "submits.tsv",
    85_253,
    "ff2baeb59cc2d64be21b3b33ebbee84f3abdd2e1e85ecf17f05913d558bae75e",
)];
const HELIOS: [Output; 1] = [(
    "helios-earth.tsv",
    22_855,
    "4a2e0c1cf6c2f727822f38c5a2fa2123ae23d0b406d2ce6d5a955a9f6c44b6ab",
)];
const NASA: [Output; 5] = [
    (
        "nasa-july/01-07.tsv",
        31_183,
        "13ac37d431e8b9f72bcae4fe3e36df313c0159f55cbfbfa803002d25f8a8dc9c",
    ),
    (
        "nasa-july/08-14.tsv",
        30_871,
        "c07b0b088d582548509605def73d65b01b3773738c1aeb32a4d0bc17a96d8f7b",
    ),
    (
        "nasa-august/05-11.tsv",
        29_594,
        "913ba72b9b80c170d789a8019d3be2949016fc768dde32f77d74e8acf374ee39",
    ),
    (
        "nasa-august/12-18.tsv",
        29_538,
        "247030bfdd87b0aa9d019cfcb940bdfe6e23a6d0a7cb80413510f72e89935e3c",
    ),
    (
        "nasa-august/19-25.tsv",
        29_476,
        "71d2cfdf4cddaa4c3f6b8479f29446fe74ad437c0d553827e03fe28d7581fe32",
    ),
];
const SEATTLE: [Output; 4] = [
    (
        "2024-01.txt",
        1_430,
        "c443acb4e86f9a1d66e1aea1f17365d6856444eb5df692ea3fb87537cee8f2b2",
    ),
    (
        "2024-04.txt",
        1_615,
        "bc88260a99a81fe3ea245b32ecc94e5f700b84bd25ad20536cbf6603ee062ddf",
    ),
    (
        "2024-07.txt",
        1_755,
        "2edb93d4e1987c4bf95dc76595f01454662e874bbf29bbb90f8d7937c4cee17b",
    ),
    (
        "2024-10.txt",
        1_626,
        "0c71eb03e8ca6674df5dd555289b48b649e9435be4207f46194ee4cf43e5a021",
    ),
];
const MOTION: [Output; 3] = [
    (
        "stw1.txt",
        4_179,
        "50a51e00d4268212b7d61ba3b3694928844a32cc9b9c348fcb2a3760a60bc257",
    ),
    (
        "stw2.txt",
        4_194,
        "ab9bc13679a1f5b381ca1df21a9d4639810a70836cb079f489a51500e79d91fa",
    ),
    (
        "stw3.txt",
        4_130,
        "2e54ac0f71c37dfbced9ec50f6bb279b26d2f2a97c4944eb579a63afcd794a17",
    ),
];

pub(crate) fn outputs(source: Source) -> &'static [Output] {
    match source {
        Source::Trace => &TRACE,
        Source::Helios => &HELIOS,
        Source::Nasa => &NASA,
        Source::Seattle => &SEATTLE,
        Source::Motion => &MOTION,
        _ => &[],
    }
}
