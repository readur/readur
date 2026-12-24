import { createInstance } from 'i18next';
import { beforeAll, describe, expect, test } from 'vitest';
import de from '../../../public/locales/de/translation.json';
import en from '../../../public/locales/en/translation.json';
import es from '../../../public/locales/es/translation.json';
import fr from '../../../public/locales/fr/translation.json';

describe('plural forms', () => {
  const i18n = createInstance();
  const say = (lng: string, key: string, count: number) =>
    i18n.getFixedT(lng)(key, { count, name: 'Montant' });

  beforeAll(async () => {
    await i18n.init({
      lng: 'en',
      resources: {
        en: { translation: en },
        de: { translation: de },
        es: { translation: es },
        fr: { translation: fr },
      },
      interpolation: { escapeValue: false },
    });
  });

  // French uses the singular for 0 as well, so that form must not say "1".
  test.each([
    ['library.filters.documentCount', '0 document'],
    ['library.bulk.metadataTitle', 'Modifier les métadonnées de 0 document'],
    ['library.bulk.metadataSetOn', 'Définir « Montant » sur 0 document'],
    ['library.bulk.metadataClearOn', 'Effacer « Montant » sur 0 document'],
  ])('French counts 0 in %s', (key, expected) => {
    expect(say('fr', key, 0)).toBe(expected);
  });

  test.each([
    ['en', ' This label is currently used by 1 document.', '2 documents.'],
    ['de', ' Dieses Label wird derzeit von 1 Dokument verwendet.', '2 Dokumenten verwendet.'],
    ['es', ' Esta etiqueta está actualmente en uso en 1 documento.', '2 documentos.'],
    ['fr', ' Cette étiquette est actuellement utilisée par 1 document.', '2 documents.'],
  ])('%s: a label in use by one or several documents', (lng, one, several) => {
    expect(say(lng, 'labels.dialogs.delete.inUseWarning', 1)).toBe(one);
    expect(say(lng, 'labels.dialogs.delete.inUseWarning', 2)).toContain(several);
  });
});
