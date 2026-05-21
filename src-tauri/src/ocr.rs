use image::DynamicImage;

pub fn extract_text(image: &DynamicImage) -> Result<String, String> {
    use windows::{
        Graphics::Imaging::BitmapDecoder,
        Media::Ocr::OcrEngine,
        Storage::Streams::{DataWriter, InMemoryRandomAccessStream},
    };

    // Write image to PNG bytes
    let mut png_bytes: Vec<u8> = Vec::new();
    image
        .write_to(&mut std::io::Cursor::new(&mut png_bytes), image::ImageFormat::Png)
        .map_err(|e| format!("PNG encode: {}", e))?;

    // Create stream with PNG data
    let stream = InMemoryRandomAccessStream::new()
        .map_err(|e| format!("Create stream: {e:?}"))?;

    let writer = DataWriter::CreateDataWriter(&stream)
        .map_err(|e| format!("Create writer: {e:?}"))?;

    writer.WriteBytes(&png_bytes)
        .map_err(|e| format!("Write: {e:?}"))?;

    writer.StoreAsync()
        .map_err(|e| format!("Store: {e:?}"))?
        .get()
        .map_err(|e| format!("Store get: {e:?}"))?;

    writer.FlushAsync()
        .map_err(|e| format!("Flush: {e:?}"))?
        .get()
        .map_err(|e| format!("Flush get: {e:?}"))?;

    // Decode PNG to SoftwareBitmap using Windows decoder
    let decoder = BitmapDecoder::CreateAsync(&stream)
        .map_err(|e| format!("Create decoder: {e:?}"))?
        .get()
        .map_err(|e| format!("Decoder get: {e:?}"))?;

    let bitmap = decoder
        .GetSoftwareBitmapAsync()
        .map_err(|e| format!("Get bitmap: {e:?}"))?
        .get()
        .map_err(|e| format!("Bitmap get: {e:?}"))?;

    let engine = OcrEngine::TryCreateFromUserProfileLanguages()
        .map_err(|e| format!("OCR engine: {e:?}"))?;

    let result = engine
        .RecognizeAsync(&bitmap)
        .map_err(|e| format!("Recognize: {e:?}"))?
        .get()
        .map_err(|e| format!("Recognize get: {e:?}"))?;

    let mut text_parts: Vec<String> = Vec::new();
    if let Ok(lines) = result.Lines() {
        for line in &lines {
            if let Ok(words) = line.Words() {
                for word in &words {
                    if let Ok(word_text) = word.Text() {
                        text_parts.push(word_text.to_string());
                    }
                }
            }
        }
    }

    let text = text_parts.join(" ");
    if text.trim().is_empty() {
        Err("No text recognized.".to_string())
    } else {
        Ok(text)
    }
}
