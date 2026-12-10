use std::fs;

use itertools::Itertools;
use sentencex::segment;
use serde::{Deserialize, Serialize};
use base64::{engine::general_purpose::STANDARD, Engine as _};


//TODO get the IP from env
const SERVER_URL: &str = "http://localhost:8881/v1/audio/speech_aligned";

#[derive(Serialize)]
struct PostText<'a> {
    input: &'a str,
}

#[derive(Deserialize)]
struct AudioResponse {
    audio_base64: String,
    words: Vec<Words>
}
#[derive(Deserialize, Serialize)]
struct Words {
    word: String,
    start: f64,
    end: f64,
}

//TODO Add Error Handling
fn chunk_by_sentences(text: &str, sentences_per_chunk: usize) -> Vec<&str> {
    let base = text.as_ptr() as usize;
    segment("en", text)
        .into_iter()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .chunks(sentences_per_chunk)
        .into_iter()
        .map(|mut groups| {
            let first = groups.next().unwrap();
            let last = groups.last().unwrap_or(first);
            let start = first.as_ptr() as usize - base;
            let end = last.as_ptr() as usize - base + last.len();
            &text[start..end]
        })
        .collect()
}

async fn post_send_to_generate(text: &str) -> AudioResponse{
    let body = PostText {
        input: text,
    };

    reqwest::Client::new()
        .post(SERVER_URL)
        .json(&body)
        .send()
        .await.expect("error")
        .error_for_status().expect("error")
        .json::<AudioResponse>()
        .await.unwrap()
}

fn parse_wav(res: &AudioResponse) -> Vec<u8>{ STANDARD.decode(&res.audio_base64).unwrap() }
fn save_wav(wav: Vec<u8>, path: String) {fs::write(path, wav).unwrap();}
fn parse_word_alignment(res: &AudioResponse) -> String {serde_json::to_string(&res.words).unwrap()}
fn save_word_alignment(words: String, path: String) {fs::write(path, words).unwrap()}

#[tokio::main]
async fn main() {
    let text = "You will rejoice to hear that no disaster has accompanied the commencement of an enterprise which you have regarded with such evil forebodings. I arrived here yesterday, and my first task is to assure my dear sister of my welfare and increasing confidence in the success of my undertaking. I am already far north of London, and as I walk in the streets of Petersburgh, I feel a cold northern breeze play upon my cheeks, which braces my nerves and fills me with delight. Do you understand this feeling? This breeze, which has travelled from the regions towards which I am advancing, gives me a foretaste of those icy climes. Inspirited by this wind of promise, my daydreams become more fervent and vivid. I try in vain to be persuaded that the pole is the seat of frost and desolation; it ever presents itself to my imagination as the region of beauty and delight. There, Margaret, the sun is for ever visible, its broad disk just skirting the horizon and diffusing a perpetual splendour. There—for with your leave, my sister, I will put some trust in preceding navigators—there snow and frost are banished; and, sailing over a calm sea, we may be wafted to a land surpassing in wonders and in beauty every region hitherto discovered on the habitable globe. Its productions and features may be without example, as the phenomena of the heavenly bodies undoubtedly are in those undiscovered solitudes. What may not be expected in a country of eternal light? I may there discover the wondrous power which attracts the needle and may regulate a thousand celestial observations that require only this voyage to render their seeming eccentricities consistent for ever. I shall satiate my ardent curiosity with the sight of a part of the world never before visited, and may tread a land never before imprinted by the foot of man. These are my enticements, and they are sufficient to conquer all fear of danger or death and to induce me to commence this laborious voyage with the joy a child feels when he embarks in a little boat, with his holiday mates, on an expedition of discovery up his native river. But supposing all these conjectures to be false, you cannot contest the inestimable benefit which I shall confer on all mankind, to the last generation, by discovering a passage near the pole to those countries, to reach which at present so many months are requisite; or by ascertaining the secret of the magnet, which, if at all possible, can only be effected by an undertaking such as mine. These reflections have dispelled the agitation with which I began my letter, and I feel my heart glow with an enthusiasm which elevates me to heaven, for nothing contributes so much to tranquillise the mind as a steady purpose—a point on which the soul may fix its intellectual eye. This expedition has been the favourite dream of my early years. I have read with ardour the accounts of the various voyages which have been made in the prospect of arriving at the North Pacific Ocean through the seas which surround the pole. You may remember that a history of all the voyages made for purposes of discovery composed the whole of our good Uncle Thomas’s library. My education was neglected, yet I was passionately fond of reading. These volumes were my study day and night, and my familiarity with them increased that regret which I had felt, as a child, on learning that my father’s dying injunction had forbidden my uncle to allow me to embark in a seafaring life. These visions faded when I perused, for the first time, those poets whose effusions entranced my soul and lifted it to heaven. I also became a poet and for one year lived in a paradise of my own creation; I imagined that I also might obtain a niche in the temple where the names of Homer and Shakespeare are consecrated. You are well acquainted with my failure and how heavily I bore the disappointment. But just at that time I inherited the fortune of my cousin, and my thoughts were turned into the channel of their earlier bent. Six years have passed since I resolved on my present undertaking. I can, even now, remember the hour from which I dedicated myself to this great enterprise. I commenced by inuring my body to hardship. I accompanied the whale-fishers on several expeditions to the North Sea; I voluntarily endured cold, famine, thirst, and want of sleep; I often worked harder than the common sailors during the day and devoted my nights to the study of mathematics, the theory of medicine, and those branches of physical science from which a naval adventurer might derive the greatest practical advantage. Twice I actually hired myself as an under-mate in a Greenland whaler, and acquitted myself to admiration. I must own I felt a little proud when my captain offered me the second dignity in the vessel and entreated me to remain with the greatest earnestness, so valuable did he consider my services. And now, dear Margaret, do I not deserve to accomplish some great purpose?";
    let chunks = chunk_by_sentences(text, 4);
    let path: String = "test/".to_string();
    for (i, chunk) in chunks.iter().enumerate() {
        let chunk_num = i.to_string();
        let res = post_send_to_generate(&chunk.to_string()).await;
        let parsed_res = parse_wav(&res);
        let parsed_words = parse_word_alignment(&res);
        save_wav(parsed_res, path.clone() + "Chunk" + "_" + chunk_num.as_str() + ".wav");
        save_word_alignment(parsed_words, path.clone() + "Chunk" + "_" + chunk_num.as_str() + ".json");
    }
}