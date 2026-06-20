#include <cstdlib>
#include <iostream>
#include <iterator>
#include <string>

#include "sudachi_capi.h"

int main(int argc, char **argv)
{
	(void)argc;
	(void)argv;

#ifdef _WIN32
	char const *dicpath = "Z:\\sudachi-dictionary\\system_small.dic";
#else
	char const *dicpath = "sudachi.dic";
#endif
	SudachiTokenizer *tokenizer = sudachi_tokenizer_new(dicpath);
	if (tokenizer == nullptr) {
		const char *error = sudachi_last_error();
		std::cerr << "failed to create Sudachi tokenizer: "
				  << (error != nullptr ? error : "unknown error") << std::endl;
		return EXIT_FAILURE;
	}

	std::string input{std::istreambuf_iterator<char>(std::cin), std::istreambuf_iterator<char>()};
	while (!input.empty() && (input.back() == '\n' || input.back() == '\r')) {
		input.pop_back();
	}

	char *result = sudachi_tokenize_to_string(tokenizer, input.c_str(), SUDACHI_MODE_A);
	if (result == nullptr) {
		const char *error = sudachi_last_error();
		std::cerr << "failed to tokenize text: "
				  << (error != nullptr ? error : "unknown error") << std::endl;
		sudachi_tokenizer_free(tokenizer);
		return EXIT_FAILURE;
	}

	std::cout << result;

	sudachi_string_free(result);
	sudachi_tokenizer_free(tokenizer);
	return EXIT_SUCCESS;
}
