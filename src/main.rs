use std::path::Path;
use zxingcpp::BarcodeFormat;

fn main() {
    let s = "6AF23ACE-5E8B-445F-834A-1D864BCBABE2";
    let fp = "qrcode.png";
    write_qrcode(fp, s).unwrap();
    read_qrcode(fp).unwrap();
}

fn write_qrcode<T: AsRef<Path>>(fp: T, s: &str)  -> anyhow::Result<()>{
    let img = zxingcpp::create(zxingcpp::BarcodeFormat::QRCode)
        .from_str(s)?
        .to_image_with(&zxingcpp::write().scale(5))?;
    image::GrayImage::from(&img).save(fp)?;
    Ok(())
}

fn read_qrcode<T: AsRef<Path>>(fp: T) -> anyhow::Result<()>{
    let img  = image::open(fp)?;

    let read_barcodes = zxingcpp::read()
        .formats(&[BarcodeFormat::QRCode, BarcodeFormat::AllLinear])
        .try_invert(false);

    let barcodes = read_barcodes.from(&img)?;

    for barcode in barcodes {
        println!("{}: {}", barcode.format(), barcode.text());
    }

    Ok(())
}
