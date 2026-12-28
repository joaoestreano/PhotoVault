-- PhotoVault — migration 0003 (PV-018): câmera dos metadados EXIF.

ALTER TABLE media ADD COLUMN camera_make TEXT;
ALTER TABLE media ADD COLUMN camera_model TEXT;
