<?php

// The mark of the php.ini in use, and whether soap is there.
echo ini_get('user_agent') ?: 'as delivered', ', ', extension_loaded('soap') ? 'with' : 'without', ' soap';
