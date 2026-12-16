//! Imágenes de fondo de los temas (RF-CFG-05). Windows decodifica el archivo (solo formatos de
//! mapa de bits ya comprobados por su firma), se reduce a un tamaño razonable y se vuelve a
//! codificar como JPEG: lo que se guarda nunca es el archivo original (sin metadatos ni formatos
//! activos). Excepción (D-38): un GIF con varios fotogramas se guarda como GIF, reconstruido sin
//! comentarios ni extensiones (`theme::clean_gif`), tras comprobar que Windows lo decodifica.

use windows::Graphics::Imaging::{
    BitmapAlphaMode, BitmapDecoder, BitmapEncoder, BitmapInterpolationMode, BitmapPixelFormat,
    BitmapTransform, ColorManagementMode, ExifOrientationMode,
};
use windows::Storage::Streams::{DataReader, DataWriter, InMemoryRandomAccessStream};
use windows::Win32::System::Com::{COINIT_MULTITHREADED, CoInitializeEx};

use crate::services::theme::{self, MAX_IMAGE_BYTES, MAX_IMAGE_SIDE, ThemeError};

/// Lado mayor de la imagen guardada: la isla expandida mide como mucho unos 600 px a escala 150 %
/// en pantallas de 200 %; más resolución solo ocuparía disco y memoria.
const STORED_SIDE: u32 = 1600;
/// Lado mayor de la copia reducida con la que se mide la luminancia.
const SAMPLE_SIDE: u32 = 64;

pub struct Background {
    /// JPEG, o GIF limpio si `animated`.
    pub data: Vec<u8>,
    pub animated: bool,
}

/// Valida, reduce y recodifica una imagen de fondo.
pub fn process(data: Vec<u8>) -> Result<Background, ThemeError> {
    if data.len() > MAX_IMAGE_BYTES {
        return Err(ThemeError::ImageTooLarge);
    }
    let kind = theme::image_kind(&data).ok_or(ThemeError::ImageFormat)?;
    let gif = (kind == theme::ImageKind::Gif)
        .then(|| theme::clean_gif(&data))
        .flatten()
        .filter(|(_, frames)| *frames > 1)
        .map(|(clean, _)| clean);
    in_mta(move || {
        if let Some(clean) = gif {
            // Mismas comprobaciones (decodificable, lado máximo) sobre el GIF ya limpio.
            decode(&clean)?;
            return Ok(Background {
                data: clean,
                animated: true,
            });
        }
        let decoder = decode(&data)?;
        // La luminancia se mide después sobre la imagen guardada (`measure`).
        let jpeg = encode_jpeg(&decoder, STORED_SIDE).map_err(|_| ThemeError::ImageFormat)?;
        Ok(Background {
            data: jpeg,
            animated: false,
        })
    })
}

/// Luminancia (percentiles 2 y 98) de una imagen ya guardada, para la capa de legibilidad.
pub fn measure(data: Vec<u8>) -> Result<(f64, f64), ThemeError> {
    in_mta(move || luma(&decode(&data)?).map_err(|_| ThemeError::ImageFormat))
}

/// WinRT necesita un apartamento COM: cada operación corre en un hilo propio (MTA) y así nunca
/// bloquea el hilo principal de la app.
fn in_mta<T: Send + 'static>(
    work: impl FnOnce() -> Result<T, ThemeError> + Send + 'static,
) -> Result<T, ThemeError> {
    std::thread::spawn(move || {
        let _ = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
        work()
    })
    .join()
    .map_err(|_| ThemeError::ImageFormat)?
}

fn decode(data: &[u8]) -> Result<BitmapDecoder, ThemeError> {
    let result = (|| -> windows::core::Result<BitmapDecoder> {
        let stream = InMemoryRandomAccessStream::new()?;
        let writer = DataWriter::CreateDataWriter(&stream)?;
        writer.WriteBytes(data)?;
        writer.StoreAsync()?.join()?;
        writer.FlushAsync()?.join()?;
        writer.DetachStream()?;
        stream.Seek(0)?;
        BitmapDecoder::CreateAsync(&stream)?.join()
    })();
    let decoder = result.map_err(|_| ThemeError::ImageFormat)?;
    let (w, h) = (
        decoder.PixelWidth().unwrap_or(0),
        decoder.PixelHeight().unwrap_or(0),
    );
    if w == 0 || h == 0 {
        return Err(ThemeError::ImageFormat);
    }
    if w.max(h) > MAX_IMAGE_SIDE {
        return Err(ThemeError::ImageTooLarge);
    }
    Ok(decoder)
}

/// Píxeles BGRA reducidos para que el lado mayor no pase de `side`.
fn pixels(decoder: &BitmapDecoder, side: u32) -> windows::core::Result<(Vec<u8>, u32, u32)> {
    let (w, h) = (decoder.PixelWidth()?, decoder.PixelHeight()?);
    let scale = (side as f64 / w.max(h) as f64).min(1.0);
    let tw = ((w as f64 * scale).round() as u32).max(1);
    let th = ((h as f64 * scale).round() as u32).max(1);
    let transform = BitmapTransform::new()?;
    transform.SetScaledWidth(tw)?;
    transform.SetScaledHeight(th)?;
    transform.SetInterpolationMode(BitmapInterpolationMode::Fant)?;
    let data = decoder
        .GetPixelDataTransformedAsync(
            BitmapPixelFormat::Bgra8,
            BitmapAlphaMode::Ignore,
            &transform,
            ExifOrientationMode::RespectExifOrientation,
            ColorManagementMode::DoNotColorManage,
        )?
        .join()?
        .DetachPixelData()?;
    Ok((data.to_vec(), tw, th))
}

fn encode_jpeg(decoder: &BitmapDecoder, side: u32) -> windows::core::Result<Vec<u8>> {
    let (data, w, h) = pixels(decoder, side)?;
    let out = InMemoryRandomAccessStream::new()?;
    let encoder = BitmapEncoder::CreateAsync(BitmapEncoder::JpegEncoderId()?, &out)?.join()?;
    encoder.SetPixelData(
        BitmapPixelFormat::Bgra8,
        BitmapAlphaMode::Ignore,
        w,
        h,
        96.0,
        96.0,
        &data,
    )?;
    encoder.FlushAsync()?.join()?;
    let size = out.Size()? as u32;
    let reader = DataReader::CreateDataReader(&out.GetInputStreamAt(0)?)?;
    reader.LoadAsync(size)?.join()?;
    let mut bytes = vec![0u8; size as usize];
    reader.ReadBytes(&mut bytes)?;
    Ok(bytes)
}

fn luma(decoder: &BitmapDecoder) -> windows::core::Result<(f64, f64)> {
    let (data, _, _) = pixels(decoder, SAMPLE_SIDE)?;
    Ok(theme::luma_percentiles(&data))
}
