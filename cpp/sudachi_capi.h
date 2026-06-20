#ifndef SUDACHI_CAPI_H
#define SUDACHI_CAPI_H

#ifdef __cplusplus
extern "C" {
#endif

typedef struct SudachiTokenizer SudachiTokenizer;

enum SudachiMode {
    SUDACHI_MODE_A = 0,
    SUDACHI_MODE_B = 1,
    SUDACHI_MODE_C = 2,
};

SudachiTokenizer *sudachi_tokenizer_new(const char *dictionary_path);
void sudachi_tokenizer_free(SudachiTokenizer *tokenizer);

char *sudachi_tokenize_to_string(
    SudachiTokenizer *tokenizer,
    const char *input,
    int mode);
void sudachi_string_free(char *value);

const char *sudachi_last_error(void);

#ifdef __cplusplus
}
#endif

#endif
