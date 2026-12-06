C     zork column comment
*     zork star comment
      PROGRAM ZORK
      INTEGER ZCOUNT
      CHARACTER*20 ZNAME
      ZNAME = 'zork text'
      ZCOUNT = 0
      DO 10 I = 1, 10
         ZCOUNT = ZCOUNT + I
   10 CONTINUE
      PRINT *, ZNAME, ZCOUNT ! zork trailing comment
      END
