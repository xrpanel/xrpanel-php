/* The smallest extension that proves the headers and phpize work. */
#include "php.h"

ZEND_BEGIN_ARG_WITH_RETURN_TYPE_INFO_EX(arginfo_sample_double, 0, 1, IS_LONG, 0)
    ZEND_ARG_TYPE_INFO(0, number, IS_LONG, 0)
ZEND_END_ARG_INFO()

PHP_FUNCTION(sample_double)
{
    zend_long number;

    ZEND_PARSE_PARAMETERS_START(1, 1)
        Z_PARAM_LONG(number)
    ZEND_PARSE_PARAMETERS_END();
    RETURN_LONG(number * 2);
}

static const zend_function_entry sample_functions[] = {
    PHP_FE(sample_double, arginfo_sample_double)
    PHP_FE_END
};

zend_module_entry sample_module_entry = {
    STANDARD_MODULE_HEADER,
    "sample",
    sample_functions,
    NULL, NULL, NULL, NULL, NULL,
    "1",
    STANDARD_MODULE_PROPERTIES
};

ZEND_GET_MODULE(sample)
