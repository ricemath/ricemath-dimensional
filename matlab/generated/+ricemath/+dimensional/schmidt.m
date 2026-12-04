function out = schmidt(varargin)
% SCHMIDT Call the C schmidt function.
% Usage: out = ricemath.dimensional.schmidt(nu, d)
% Inputs: coherent SI units for physical values; exact structs use C field names.
% Output: dimensionless real array or a struct with C field names.
% Errors: ricemath:dimensional:<kind>, with C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    out = ricemath_dimensional_call('schmidt', varargin{:});
end
