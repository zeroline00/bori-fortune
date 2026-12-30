const MAX = 10 * 1024 * 1024;

// Checks that the file really decodes as a picture before handing it to the app.
export async function saveAvatar(invoke, slot, file) {
  if (!file || file.size > MAX) throw new Error('image');
  const bitmap = await createImageBitmap(file);
  bitmap.close();
  await invoke('set_avatar', { slot, bytes: Array.from(new Uint8Array(await file.arrayBuffer())) });
}
