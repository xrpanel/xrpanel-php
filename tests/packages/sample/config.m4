PHP_ARG_ENABLE([sample],
  [whether to enable the sample],
  [AS_HELP_STRING([--enable-sample], [Enable the sample])],
  [yes])

if test "$PHP_SAMPLE" != "no"; then
  PHP_NEW_EXTENSION([sample], [sample.c], [$ext_shared])
fi
